use backend::conf;
use backend::db::Db;
use backend::traits::db_traits::DBTraits;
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
    // Store SHA256 hash of "password123" instead of plain text
    let password_hash = "ef92b778bafe771e89245b89ecbc08a44a4e166c06659911881f383d4473e94f";
    db.create_user("dummy@example.com", password_hash, "dummy")
        .await
        .unwrap();
}
async fn helper_create_unique_user(db: &Db, email: &str, nickname: &str) -> i32 {
    if let Ok(Some((user, _))) = db.get_user_for_login(email).await {
        return user.id;
    }
    // Store SHA256 hash of "pass123" instead of plain text
    let password_hash = "9b8769a4a742959a2d0298c36fb70623f2dfacda8436237df08d8dfd5b37374c";
    db.create_user(email, password_hash, nickname)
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
    // Should be SHA256 hash of "password123"
    assert_eq!(
        password_hash,
        "ef92b778bafe771e89245b89ecbc08a44a4e166c06659911881f383d4473e94f"
    );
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
