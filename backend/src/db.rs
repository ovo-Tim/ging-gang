use crate::auth::{ChatMessage, User};
use crate::conf;
use crate::friend_request::SendFriendRequestOutcome;
use crate::traits::db_traits::DBTraits;
use pgvector::Vector as PgVector;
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
const DB_SET_USER_MAIN_VECTOR_SQL: &str = include_str!("sql/set_user_main_vector.sql");
const DB_SET_USER_OTHER_VECTORS_SQL: &str = include_str!("sql/set_user_other_vectors.sql");
const DB_GET_SIMILAR_USERS_SQL: &str = include_str!("sql/get_similar_users.sql");
const SQL_ADD_FRIEND: &str = "
    INSERT INTO user_friends (user_a_id, user_b_id, status)
    VALUES ($1, $2, 'Friends')
    ON CONFLICT (user_a_id, user_b_id) DO NOTHING
";
const DB_MARK_READ_SQL: &str = include_str!("sql/mark_read.sql");

const DB_GET_UNREAD_COUNT_SQL: &str = include_str!("sql/get_unread_count.sql");
const DB_GET_FRIEND_LIST_SQL: &str = include_str!("sql/get_friend_list.sql");
const DB_GET_FRIEND_STATUS_SQL: &str = include_str!("sql/get_friend_status.sql");
const DB_GET_PENDING_FRIENDS_SQL: &str = include_str!("sql/get_pending_friends.sql");
const DB_GET_SENT_PENDING_FRIENDS_SQL: &str = include_str!("sql/get_sent_pending_friends.sql");
const DB_SEND_FRIEND_REQUEST_SQL: &str = include_str!("sql/send_friend_request.sql");
const DB_ACCEPT_FRIEND_REQUEST_SQL: &str = include_str!("sql/accept_friend_request.sql");
const DB_DENY_FRIEND_REQUEST_SQL: &str = include_str!("sql/deny_friend_request.sql");
const DB_BLOCK_USER_SQL: &str = include_str!("sql/block_user.sql");
const DB_UNBLOCK_USER_SQL: &str = include_str!("sql/unblock_user.sql");
const DB_GET_BLOCKED_USERS_SQL: &str = include_str!("sql/get_blocked_users.sql");
const DB_GET_BLOCKED_BY_USERS_SQL: &str = include_str!("sql/get_blocked_by_users.sql");
const DB_GET_PFP_SQL: &str = include_str!("sql/get_pfp.sql");
const DB_SET_PFP_SQL: &str = include_str!("sql/set_pfp.sql");
const DB_SET_USER_CUSTOMIZED_DESCRIPTION_SQL: &str = include_str!("sql/set_user_customized_description.sql");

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

    /// Returns the user and password hash for the given email.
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
                description: row.get("description"),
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
                description: row.get("description"),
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

    async fn set_user_main_vector(&self, user_id: i32, main_vector: &[f32]) -> Result<(), Error> {
        let main_vector_vec = PgVector::from(main_vector.to_vec());

        self.client
            .execute(DB_SET_USER_MAIN_VECTOR_SQL, &[&user_id, &main_vector_vec])
            .await?;

        Ok(())
    }

    async fn set_user_other_vectors(
        &self,
        user_id: i32,
        personality_vector: &[f32],
        hobbies_vector: &[f32],
        profession_interests_vector: &[f32],
    ) -> Result<(), Error> {
        let personality_vec = PgVector::from(personality_vector.to_vec());
        let hobbies_vec = PgVector::from(hobbies_vector.to_vec());
        let profession_vec = PgVector::from(profession_interests_vector.to_vec());

        self.client
            .execute(
                DB_SET_USER_OTHER_VECTORS_SQL,
                &[&user_id, &personality_vec, &hobbies_vec, &profession_vec],
            )
            .await?;

        Ok(())
    }

    async fn get_friend_list(&self, user_id: i32) -> Result<Vec<User>, Error> {
        let rows = self
            .client
            .query(DB_GET_FRIEND_LIST_SQL, &[&user_id])
            .await?;

        let friends = rows
            .iter()
            .map(|row| User {
                id: row.get("user_id"),
                nickname: row.get("nickname"),
                email: row.get("email"),
                description: row.get("description"),
            })
            .collect();

        Ok(friends)
    }

    async fn send_friend_request(
        &self,
        requester_id: i32,
        target_id: i32,
    ) -> Result<SendFriendRequestOutcome, Error> {
        if requester_id == target_id {
            return Ok(SendFriendRequestOutcome::SelfAdd);
        }
        if self.get_user_by_id(target_id).await?.is_none() {
            return Ok(SendFriendRequestOutcome::TargetNotFound);
        }
        let (id_a, id_b) = if requester_id < target_id {
            (requester_id, target_id)
        } else {
            (target_id, requester_id)
        };
        let row = self
            .client
            .query_opt(DB_GET_FRIEND_STATUS_SQL, &[&id_a, &id_b])
            .await?;
        let status: Option<String> = row.map(|r| r.get("status"));
        match status.as_deref() {
            Some("Friends") => return Ok(SendFriendRequestOutcome::AlreadyFriends),
            Some("Pending") => return Ok(SendFriendRequestOutcome::AlreadyPending),
            Some("Blocked") => return Ok(SendFriendRequestOutcome::Blocked),
            _ => {}
        }
        self.client
            .execute(DB_SEND_FRIEND_REQUEST_SQL, &[&id_a, &id_b, &requester_id])
            .await?;
        Ok(SendFriendRequestOutcome::Sent)
    }

    async fn accept_friend_request(&self, accepter_id: i32, other_id: i32) -> Result<bool, Error> {
        let (id_a, id_b) = if accepter_id < other_id {
            (accepter_id, other_id)
        } else {
            (other_id, accepter_id)
        };
        if accepter_id != id_a && accepter_id != id_b {
            return Ok(false);
        }
        let n = self
            .client
            .execute(DB_ACCEPT_FRIEND_REQUEST_SQL, &[&id_a, &id_b])
            .await?;
        Ok(n > 0)
    }

    async fn deny_friend_request(&self, denier_id: i32, other_id: i32) -> Result<bool, Error> {
        let (id_a, id_b) = if denier_id < other_id {
            (denier_id, other_id)
        } else {
            (other_id, denier_id)
        };
        if denier_id != id_a && denier_id != id_b {
            return Ok(false);
        }
        let n = self
            .client
            .execute(DB_DENY_FRIEND_REQUEST_SQL, &[&id_a, &id_b])
            .await?;
        Ok(n > 0)
    }

    async fn block_user(&self, blocker_id: i32, target_id: i32) -> Result<bool, Error> {
        if blocker_id == target_id {
            return Ok(false);
        }
        if self.get_user_by_id(target_id).await?.is_none() {
            return Ok(false);
        }
        let (id_a, id_b) = if blocker_id < target_id {
            (blocker_id, target_id)
        } else {
            (target_id, blocker_id)
        };
        self.client
            .execute(DB_BLOCK_USER_SQL, &[&id_a, &id_b, &blocker_id])
            .await?;
        Ok(true)
    }

    async fn unblock_user(&self, unblocker_id: i32, target_id: i32) -> Result<bool, Error> {
        if unblocker_id == target_id {
            return Ok(false);
        }
        let (id_a, id_b) = if unblocker_id < target_id {
            (unblocker_id, target_id)
        } else {
            (target_id, unblocker_id)
        };
        let rows_affected = self.client
            .execute(DB_UNBLOCK_USER_SQL, &[&id_a, &id_b, &unblocker_id])
            .await?;
        Ok(rows_affected > 0)
    }

    async fn get_blocked_users(&self, user_id: i32) -> Result<Vec<User>, Error> {
        let rows = self
            .client
            .query(DB_GET_BLOCKED_USERS_SQL, &[&user_id])
            .await?;

        let blocked = rows
            .iter()
            .map(|row| User {
                id: row.get("user_id"),
                nickname: row.get("nickname"),
                email: row.get("email"),
                description: row.get("description"),
            })
            .collect();

        Ok(blocked)
    }

    async fn get_blocked_by_users(&self, user_id: i32) -> Result<Vec<User>, Error> {
        let rows = self
            .client
            .query(DB_GET_BLOCKED_BY_USERS_SQL, &[&user_id])
            .await?;

        let blocked_by = rows
            .iter()
            .map(|row| User {
                id: row.get("user_id"),
                nickname: row.get("nickname"),
                email: row.get("email"),
                description: row.get("description"),
            })
            .collect();

        Ok(blocked_by)
    }

    async fn get_pending_friends(&self, user_id: i32) -> Result<Vec<User>, Error> {
        let rows = self
            .client
            .query(DB_GET_PENDING_FRIENDS_SQL, &[&user_id])
            .await?;

        let pending = rows
            .iter()
            .map(|row| User {
                id: row.get("user_id"),
                nickname: row.get("nickname"),
                email: row.get("email"),
                description: row.get("description"),
            })
            .collect();

        Ok(pending)
    }

    async fn get_sent_pending_friends(&self, user_id: i32) -> Result<Vec<User>, Error> {
        let rows = self
            .client
            .query(DB_GET_SENT_PENDING_FRIENDS_SQL, &[&user_id])
            .await?;

        let sent_pending = rows
            .iter()
            .map(|row| User {
                id: row.get("user_id"),
                nickname: row.get("nickname"),
                email: row.get("email"),
                description: row.get("description"),
            })
            .collect();

        Ok(sent_pending)
    }

    async fn find_similar_users(
        &self,
        user_id: i32,
        main_weight: f32,
        personality_weight: f32,
        hobbies_weight: f32,
        profession_weight: f32,
        limit: i64,
    ) -> Result<Vec<(User, f64)>, Error> {
        let rows = self
            .client
            .query(
                DB_GET_SIMILAR_USERS_SQL,
                &[
                    &user_id,
                    &main_weight,
                    &personality_weight,
                    &hobbies_weight,
                    &profession_weight,
                    &limit,
                ],
            )
            .await?;

        let mut results: Vec<(User, f64)> = rows
            .iter()
            .map(|row| {
                let user = User {
                    id: row.get("user_id"),
                    nickname: row.get("nickname"),
                    email: String::new(),
                    description: row.get("description"),
                };
                let distance: f64 = row.get("distance");
                (user, distance)
            })
            .collect();

        // Normalize distances to 0-1 range
        if !results.is_empty() {
            let min_dist = results
                .iter()
                .map(|(_, d)| *d)
                .fold(f64::INFINITY, f64::min);
            let max_dist = results.iter().map(|(_, d)| *d).fold(0.0, f64::max);

            if max_dist > min_dist {
                // Normalize: (distance - min) / (max - min)
                for (_, distance) in &mut results {
                    *distance = (*distance - min_dist) / (max_dist - min_dist);
                }
            } else {
                // All distances are the same, set to 0.0 (or 1.0, but 0.0 means most similar)
                for (_, distance) in &mut results {
                    *distance = 0.0;
                }
            }
        }

        Ok(results)
    }

    async fn get_pfp(&self, user_id: i32) -> Result<Option<(Vec<u8>, String)>, Error> {
        let row = self.client.query_opt(DB_GET_PFP_SQL, &[&user_id]).await?;

        if let Some(row) = row {
            let data: Vec<u8> = row.get("avatar_data");
            let mime: String = row.get("mime_type");
            Ok(Some((data, mime)))
        } else {
            Ok(None)
        }
    }

    async fn set_pfp(
        &self,
        user_id: i32,
        avatar_data: &[u8],
        mime_type: &str,
    ) -> Result<(), Error> {
        self.client
            .execute(DB_SET_PFP_SQL, &[&user_id, &avatar_data, &mime_type])
            .await?;
        Ok(())
    }

    async fn set_user_customized_description(&self, user_id: i32, description: &str) -> Result<(), Error> {
        self.client
            .execute(DB_SET_USER_CUSTOMIZED_DESCRIPTION_SQL, &[&description, &user_id])
            .await?;
        Ok(())
    }
}
