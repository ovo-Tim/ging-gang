use crate::conf;
use crate::auth::User;
use tokio_postgres::{Error, NoTls};
use tracing::{info, warn};

const DB_CHECK_SQL: &str = include_str!("sql/db_check.sql");
const DB_INIT_SQL: &str = include_str!("sql/db_init.sql");
const DB_CREATE_USER_SQL: &str = include_str!("sql/create_user.sql");

pub struct Db {
    client: tokio_postgres::Client,
}

impl Db {
    pub async fn new(conf: &conf::DbConfig) -> Result<Self, Error> {
        let (client, conn) = tokio_postgres::connect(&conf.conn_conf, NoTls).await?;
        tokio::spawn(async move {
            if let Err(e) = conn.await {
                eprintln!("connection error: {}", e);
            }
        });
        Ok(Self { client })
    }
    pub async fn init(&self) -> Result<(), Error> {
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
    pub async fn create_user(
        &self,
        email: &str,
        password: &str,
        nickname: &str,
    ) -> Result<i32, Error> {
        let user_id: i32 = self
            .client
            .query_one(DB_CREATE_USER_SQL, &[&nickname, &email, &password])
            .await?
            .get(0);
        Ok(user_id)
    }
    
    pub async fn get_user_for_login(&self, email: &str) -> Result<Option<(User, String)>, Error> {
        
        let sql = "
            SELECT b.user_id, b.nickname, l.email, l.password_hash
            FROM user_base b
            JOIN user_login l ON b.user_id = l.user_id
            WHERE l.email = $1
        ";
        
        let row = self.client.query_opt(sql, &[&email]).await?;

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

    pub async fn get_user_by_id(&self, id: i32) -> Result<Option<User>, Error> {
        let sql = "
            SELECT b.user_id, b.nickname, l.email 
            FROM user_base b
            JOIN user_login l ON b.user_id = l.user_id
            WHERE b.user_id = $1
        ";
        let row = self.client.query_opt(sql, &[&id]).await?;
        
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
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::conf;
    use tracing::Level;
    use tracing_subscriber::{filter::EnvFilter, prelude::*};
    #[tokio::test]
    async fn test_db() {
        let filter = EnvFilter::builder()
            .with_default_directive(Level::INFO.into())
            .from_env_lossy();
        tracing_subscriber::registry()
            .with(tracing_subscriber::fmt::layer())
            .with(filter)
            .init();
        let conf = conf::DbConfig {
            conn_conf: "host=localhost dbname=test_db user=ggg".to_string(),
        };
        let db = Db::new(&conf).await.unwrap();
        db.init().await.unwrap();
    }
}
