use crate::auth::{ChatMessage, User};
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
const DB_CREATE_TEXT_MSG_SQL: &str = include_str!("sql/create_text_message.sql");
const DB_CREATE_IMAGE_MSG_SQL: &str = include_str!("sql/create_image_message.sql");
const DB_GET_CHAT_HISTORY_SQL: &str = include_str!("sql/get_chat_history.sql");
const DB_GET_CHAT_IMAGE_SQL: &str = include_str!("sql/get_chat_image.sql");
const DB_CHECK_FRIEND_SQL: &str = include_str!("sql/check_friend.sql");
const DB_SET_USER_DESCRIPTION_SQL: &str = include_str!("sql/set_user_description.sql");
const SQL_ADD_FRIEND: &str = "
    INSERT INTO user_friends (user_a_id, user_b_id, status)
    VALUES ($1, $2, 'Friends')
    ON CONFLICT (user_a_id, user_b_id) DO NOTHING
";
const DB_MARK_READ_SQL: &str = include_str!("sql/mark_read.sql");

const DB_GET_UNREAD_COUNT_SQL: &str = include_str!("sql/get_unread_count.sql");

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

    async fn create_text_message(
        &self,
        sender_id: i32,
        receiver_id: i32,
        content: &str,
    ) -> Result<i64, Error> {
        let row = self
            .client
            .query_one(
                DB_CREATE_TEXT_MSG_SQL,
                &[&sender_id, &receiver_id, &content],
            )
            .await?;
        Ok(row.get("message_id"))
    }

    async fn create_image_message(
        &self,
        sender_id: i32,
        receiver_id: i32,
        image_data: &[u8],
        mime_type: &str,
    ) -> Result<i64, Error> {
        let row = self
            .client
            .query_one(
                DB_CREATE_IMAGE_MSG_SQL,
                &[&sender_id, &receiver_id, &image_data, &mime_type],
            )
            .await?;

        let msg_id: i64 = row.get("message_id");
        Ok(msg_id)
    }

    async fn check_is_friend(&self, user_id_1: i32, user_id_2: i32) -> Result<bool, Error> {
        let (id_a, id_b) = if user_id_1 < user_id_2 {
            (user_id_1, user_id_2)
        } else {
            (user_id_2, user_id_1)
        };

        let row = self
            .client
            .query_opt(DB_CHECK_FRIEND_SQL, &[&id_a, &id_b])
            .await?;

        Ok(row.is_some())
    }

    async fn get_chat_image(
        &self,
        message_id: i64,
        request_user_id: i32,
    ) -> Result<Option<(Vec<u8>, String)>, Error> {
        let row = self
            .client
            .query_opt(DB_GET_CHAT_IMAGE_SQL, &[&message_id, &request_user_id])
            .await?;

        if let Some(row) = row {
            let data: Vec<u8> = row.get("image_data");
            let mime: String = row.get("mime_type");
            Ok(Some((data, mime)))
        } else {
            Ok(None)
        }
    }

    async fn get_chat_history(
        &self,
        user_a: i32,
        user_b: i32,
        last_id: Option<i64>,
        limit: i64,
    ) -> Result<Vec<ChatMessage>, Error> {
        let cursor = last_id.unwrap_or(i64::MAX);

        let rows = self
            .client
            .query(
                DB_GET_CHAT_HISTORY_SQL,
                &[&user_a, &user_b, &cursor, &limit],
            )
            .await?;

        let messages = rows
            .iter()
            .map(|row| ChatMessage {
                message_id: row.get("message_id"),
                sender_id: row.get("sender_id"),
                receiver_id: row.get("receiver_id"),
                content: row.get("content"),
                message_type: row.get("message_type"),
                created_at: row.get("created_at"),
                is_read: row.get("is_read"),
            })
            .collect();

        Ok(messages)
    }

    async fn mark_messages_read(&self, receiver_id: i32, sender_id: i32) -> Result<(), Error> {
        self.client
            .execute(DB_MARK_READ_SQL, &[&receiver_id, &sender_id])
            .await?;
        Ok(())
    }

    async fn get_unread_counts(&self, user_id: i32) -> Result<Vec<(i32, i64)>, Error> {
        let rows = self
            .client
            .query(DB_GET_UNREAD_COUNT_SQL, &[&user_id])
            .await?;

        let result = rows
            .iter()
            .map(|row| (row.get("sender_id"), row.get("unread_count")))
            .collect();

        Ok(result)
    }

    async fn add_friend(&self, user_a: i32, user_b: i32) -> Result<(), Error> {
        let (id_min, id_max) = if user_a < user_b {
            (user_a, user_b)
        } else {
            (user_b, user_a)
        };

        self.client
            .execute(SQL_ADD_FRIEND, &[&id_min, &id_max])
            .await?;

        Ok(())
    }

    async fn set_user_description(
        &self,
        user_id: i32,
        main_description: &str,
        personality: &str,
        hobbies: &str,
        profession_interests: &str,
    ) -> Result<(), Error> {
        self.client
            .execute(
                DB_SET_USER_DESCRIPTION_SQL,
                &[
                    &user_id,
                    &main_description,
                    &personality,
                    &hobbies,
                    &profession_interests,
                ],
            )
            .await?;

        Ok(())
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
    async fn helper_create_unique_user(db: &Db, email: &str, nickname: &str) -> i32 {
        if let Ok(Some((user, _))) = db.get_user_for_login(email).await {
            return user.id;
        }
        db.create_user(email, "pass123", nickname)
            .await
            .expect("Failed to create test user")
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

    #[tokio::test]
    async fn test_chat_text_flow() {
        let db = init_test_db().await;

        let u1 = helper_create_unique_user(&db, "aaa@chat.com", "Alice").await;
        let u2 = helper_create_unique_user(&db, "bbb@chat.com", "Bob").await;

        // 1. Alice -> Bob
        let msg1_content = "Hello Bob!";
        let msg1_id = db
            .create_text_message(u1, u2, msg1_content)
            .await
            .expect("Failed to send text message");

        // 2. Bob -> Alice
        let msg2_content = "Hi Alice, long time no see.";
        let msg2_id = db
            .create_text_message(u2, u1, msg2_content)
            .await
            .expect("Failed to reply text message");

        let history = db
            .get_chat_history(u1, u2, None, 10)
            .await
            .expect("Failed to get history");

        assert!(history.len() >= 2);

        let found_msg2 = history.iter().find(|m| m.message_id == msg2_id).unwrap();
        assert_eq!(found_msg2.content, msg2_content);
        assert_eq!(found_msg2.is_read, false); // 默认为未读

        let found_msg1 = history.iter().find(|m| m.message_id == msg1_id).unwrap();
        assert_eq!(found_msg1.content, msg1_content);

        let unread_bob = db.get_unread_counts(u2).await.unwrap();
        let unread_from_u1_for_bob = unread_bob.iter().find(|(sender_id, _)| *sender_id == u1);
        assert!(
            unread_from_u1_for_bob.is_some(),
            "Bob should have at least one unread message from Alice"
        );
        let (_, unread_count_bob) = unread_from_u1_for_bob.unwrap();
        assert!(
            *unread_count_bob >= 1,
            "Unread count from Alice to Bob should be at least 1"
        );

        let unread_alice = db.get_unread_counts(u1).await.unwrap();
        let unread_from_u2_for_alice = unread_alice.iter().find(|(sender_id, _)| *sender_id == u2);
        assert!(
            unread_from_u2_for_alice.is_some(),
            "Alice should have at least one unread message from Bob"
        );
        let (_, unread_count_alice) = unread_from_u2_for_alice.unwrap();
        assert!(
            *unread_count_alice >= 1,
            "Unread count from Bob to Alice should be at least 1"
        );

        db.mark_messages_read(u2, u1).await.unwrap();

        let unread_bob_after = db.get_unread_counts(u2).await.unwrap();
        assert!(
            !unread_bob_after
                .iter()
                .any(|(sender_id, _)| *sender_id == u1),
            "Bob should have no unread messages from Alice after marking as read"
        );

        let history_after = db.get_chat_history(u1, u2, None, 10).await.unwrap();
        let msg1_after = history_after
            .iter()
            .find(|m| m.message_id == msg1_id)
            .unwrap();
        assert_eq!(msg1_after.is_read, true);
    }

    #[tokio::test]
    async fn test_chat_image_flow() {
        let db = init_test_db().await;

        let u1 = helper_create_unique_user(&db, "ccc@img.com", "Cat").await;
        let u2 = helper_create_unique_user(&db, "ddd@img.com", "Dog").await;
        let u3 = helper_create_unique_user(&db, "hhh@img.com", "Hacker").await;

        let raw_image_data = vec![0x89, 0x50, 0x4E, 0x47];
        let mime_type = "image/png";

        let msg_id = db
            .create_image_message(u1, u2, &raw_image_data, mime_type)
            .await
            .expect("Failed to create image message");

        let history = db.get_chat_history(u1, u2, None, 5).await.unwrap();
        let msg_in_history = history
            .iter()
            .find(|m| m.message_id == msg_id)
            .expect("Image message should appear in history");

        assert_eq!(msg_in_history.message_type, "image");
        assert_eq!(msg_in_history.content, "[Image]");
        assert_eq!(msg_in_history.sender_id, u1);

        let unread = db.get_unread_counts(u2).await.unwrap();
        let unread_from_u1 = unread.iter().find(|(sender_id, _)| *sender_id == u1);
        assert!(
            unread_from_u1.is_some(),
            "Receiver should have at least one unread image message from sender"
        );
        let (_, unread_count) = unread_from_u1.unwrap();
        assert!(
            *unread_count >= 1,
            "Unread image message count should be at least 1"
        );

        let img_u1 = db
            .get_chat_image(msg_id, u1)
            .await
            .expect("Database query failed");
        assert!(img_u1.is_some(), "Sender should be able to view image");
        let (data1, mime1) = img_u1.unwrap();
        assert_eq!(data1, raw_image_data);
        assert_eq!(mime1, mime_type);

        let img_u2 = db
            .get_chat_image(msg_id, u2)
            .await
            .expect("Database query failed");
        assert!(img_u2.is_some(), "Receiver should be able to view image");

        let img_u3 = db
            .get_chat_image(msg_id, u3)
            .await
            .expect("Database query failed");
        assert!(
            img_u3.is_none(),
            "Unrelated user should NOT be able to view image"
        );

        let missing_img = db.get_chat_image(99999999, u1).await.unwrap();
        assert!(missing_img.is_none());
    }
}
