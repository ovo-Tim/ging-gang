use crate::auth::User;
use crate::conf;
use crate::traits::db_traits::DBTraits;
use tokio_postgres::{Error, NoTls};
use tracing::{info, warn};

const DB_CHECK_SQL: &str = include_str!("sql/db_check.sql");
const DB_INIT_SQL: &str = include_str!("sql/db_init.sql");
const DB_CREATE_USER_SQL: &str = include_str!("sql/create_user.sql");
const DB_GET_USER_FOR_LOGIN_SQL: &str = include_str!("sql/get_user_for_login.sql");
const DB_GET_USER_BY_ID_SQL: &str = include_str!("sql/get_user_by_id.sql");
const DB_CHECK_EXISTS_SQL: &str =
    "SELECT EXISTS(SELECT user_login.user_id FROM user_login WHERE user_login.email = $1)";

pub struct Db {
    client: tokio_postgres::Client,
}

impl DBTraits for Db {
    async fn new(conf: &conf::DbConfig) -> Result<Self, Error> {
        let (client, conn) = tokio_postgres::connect(&conf.conn_conf, NoTls).await?;
        tokio::spawn(async move {
            if let Err(e) = conn.await {
                eprintln!("connection error: {}", e);
            }
        });
        Ok(Self { client })
    }
    async fn init(&self) -> Result<(), Error> {
        let is_ready: bool = self.client.query_one(DB_CHECK_SQL, &[]).await?.get(0);
        if is_ready {
            info!("database already initialized");
            return Ok(());
        }
        warn!("database not initialized, initializing...");
        self.client.batch_execute(DB_INIT_SQL).await?;
        info!("database initialized");
        Ok(())
    }
    async fn create_user(&self, email: &str, password: &str, nickname: &str) -> Result<i32, Error> {
        let user_id: i32 = self
            .client
            .query_one(DB_CREATE_USER_SQL, &[&nickname, &email, &password])
            .await?
            .get(0);
        Ok(user_id)
    }

    async fn get_user_for_login(&self, email: &str) -> Result<Option<(User, String)>, Error> {
        let row = self
            .client
            .query_opt(DB_GET_USER_FOR_LOGIN_SQL, &[&email])
            .await?;

        if let Some(row) = row {
            let user = User {
                id: row.get("user_id"),
                nickname: row.get("nickname"),
                email: row.get("email"),
            };
            let hash: String = row.get("password_hash");
            Ok(Some((user, hash)))
        } else {
            Ok(None)
        }
    }

    async fn get_user_by_id(&self, id: i32) -> Result<Option<User>, Error> {
        let row = self.client.query_opt(DB_GET_USER_BY_ID_SQL, &[&id]).await?;

        if let Some(row) = row {
            Ok(Some(User {
                id: row.get("user_id"),
                nickname: row.get("nickname"),
                email: row.get("email"),
            }))
        } else {
            Ok(None)
        }
    }

    async fn check_exists(&self, email: &str) -> Result<bool, Error> {
        let exists: bool = self
            .client
            .query_one(DB_CHECK_EXISTS_SQL, &[&email])
            .await?
            .get(0);
        Ok(exists)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::conf;
    use crate::traits::db_traits::DBTraits;
    use std::sync::Once;
    use tracing::Level;
    use tracing_subscriber::{filter::EnvFilter, prelude::*};

    static INIT: Once = Once::new();

    async fn test_setup() {
        INIT.call_once(|| {
            let filter = EnvFilter::builder()
                .with_default_directive(Level::INFO.into())
                .from_env_lossy();
            tracing_subscriber::registry()
                .with(tracing_subscriber::fmt::layer())
                .with(filter)
                .init();
        });
    }

    async fn init_test_db() -> Db {
        test_setup().await;
        let conf = conf::DbConfig {
            conn_conf: "host=localhost dbname=test_db user=ggg".to_string(),
        };
        let db = Db::new(&conf).await.unwrap();
        db.init().await.unwrap();
        db
    }
    #[tokio::test]
    async fn test_init_db() {
        init_test_db().await;
    }

    async fn create_dummy_user(db: &Db) {
        if db.check_exists("dummy@example.com").await.unwrap() {
            return;
        }
        db.create_user("dummy@example.com", "password_hash123", "dummy")
            .await
            .unwrap();
    }
    #[tokio::test]
    async fn test_create_dummy_user() {
        let db = init_test_db().await;
        create_dummy_user(&db).await;
    }

    #[tokio::test]
    async fn test_get_user_by_id() {
        let db = init_test_db().await;
        create_dummy_user(&db).await;
        let user_id = db
            .get_user_for_login("dummy@example.com")
            .await
            .unwrap()
            .unwrap()
            .0
            .id;
        let user = db.get_user_by_id(user_id).await.unwrap().unwrap();
        assert_eq!(user.id, user_id);
    }

    #[tokio::test]
    async fn test_get_password_hash() {
        let db = init_test_db().await;
        create_dummy_user(&db).await;
        let password_hash = db
            .get_user_for_login("dummy@example.com")
            .await
            .unwrap()
            .unwrap()
            .1;
        assert_eq!(password_hash, "password_hash123");
    }

    #[tokio::test]
    async fn test_get_user_by_id_not_found() {
        let db = init_test_db().await;
        let user = db.get_user_by_id(999).await.unwrap();
        assert!(user.is_none());
    }
}
