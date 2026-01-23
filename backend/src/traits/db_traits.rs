use crate::auth::{ChatMessage, User};
use crate::conf;
use std::future::Future;
use tokio_postgres::Error;

pub trait DBTraits: Sized {
    fn new(conf: &conf::DbConfig) -> impl Future<Output = Result<Self, Error>> + Send;

    fn init(&self) -> impl Future<Output = Result<(), Error>> + Send;

    fn create_user(
        &self,
        email: &str,
        password: &str,
        nickname: &str,
    ) -> impl Future<Output = Result<i32, Error>> + Send;

    fn get_user_for_login(
        &self,
        email: &str,
    ) -> impl Future<Output = Result<Option<(User, String)>, Error>> + Send;

    fn get_user_by_id(&self, id: i32) -> impl Future<Output = Result<Option<User>, Error>> + Send;

    fn check_exists(&self, email: &str) -> impl Future<Output = Result<bool, Error>> + Send;

    fn create_text_message(
        &self,
        sender_id: i32,
        receiver_id: i32,
        content: &str,
    ) -> impl Future<Output = Result<i64, Error>> + Send;

    fn create_image_message(
        &self,
        sender_id: i32,
        receiver_id: i32,
        image_data: &[u8],
        mime_type: &str,
    ) -> impl Future<Output = Result<i64, Error>> + Send;

    fn get_chat_history(
        &self,
        user_a: i32,
        user_b: i32,
        last_id: Option<i64>,
        limit: i64,
    ) -> impl Future<Output = Result<Vec<ChatMessage>, Error>> + Send;

    fn check_is_friend(
        &self,
        user_id_1: i32,
        user_id_2: i32,
    ) -> impl Future<Output = Result<bool, Error>> + Send;

    fn get_chat_image(
        &self,
        message_id: i64,
        request_user_id: i32,
    ) -> impl Future<Output = Result<Option<(Vec<u8>, String)>, Error>> + Send;

    fn mark_messages_read(
        &self,
        receiver_id: i32,
        sender_id: i32,
    ) -> impl Future<Output = Result<(), Error>> + Send;

    fn get_unread_counts(
        &self,
        user_id: i32,
    ) -> impl Future<Output = Result<Vec<(i32, i64)>, Error>> + Send;

    fn add_friend(
        &self,
        user_a: i32,
        user_b: i32,
    ) -> impl Future<Output = Result<(), Error>> + Send;

    fn set_user_description(
        &self,
        user_id: i32,
        main_description: &str,
        personality: &str,
        hobbies: &str,
        profession_interests: &str,
    ) -> impl Future<Output = Result<(), Error>> + Send;

    fn set_user_main_vector(
        &self,
        user_id: i32,
        main_vector: &[f32],
    ) -> impl Future<Output = Result<(), Error>> + Send;

    fn set_user_other_vectors(
        &self,
        user_id: i32,
        personality_vector: &[f32],
        hobbies_vector: &[f32],
        profession_interests_vector: &[f32],
    ) -> impl Future<Output = Result<(), Error>> + Send;

    fn get_friend_list(
        &self,
        user_id: i32,
    ) -> impl Future<Output = Result<Vec<User>, Error>> + Send;

    fn send_friend_request(
        &self,
        requester_id: i32,
        target_id: i32,
    ) -> impl Future<Output = Result<crate::friend_request::SendFriendRequestOutcome, Error>> + Send;

    fn accept_friend_request(
        &self,
        accepter_id: i32,
        other_id: i32,
    ) -> impl Future<Output = Result<bool, Error>> + Send;

    fn deny_friend_request(
        &self,
        denier_id: i32,
        other_id: i32,
    ) -> impl Future<Output = Result<bool, Error>> + Send;

    fn block_user(
        &self,
        blocker_id: i32,
        target_id: i32,
    ) -> impl Future<Output = Result<bool, Error>> + Send;

    fn unblock_user(
        &self,
        unblocker_id: i32,
        target_id: i32,
    ) -> impl Future<Output = Result<bool, Error>> + Send;

    fn get_blocked_users(
        &self,
        user_id: i32,
    ) -> impl Future<Output = Result<Vec<User>, Error>> + Send;

    fn get_blocked_by_users(
        &self,
        user_id: i32,
    ) -> impl Future<Output = Result<Vec<User>, Error>> + Send;

    fn get_pending_friends(
        &self,
        user_id: i32,
    ) -> impl Future<Output = Result<Vec<User>, Error>> + Send;

    fn get_sent_pending_friends(
        &self,
        user_id: i32,
    ) -> impl Future<Output = Result<Vec<User>, Error>> + Send;

    fn find_similar_users(
        &self,
        user_id: i32,
        main_weight: f32,
        personality_weight: f32,
        hobbies_weight: f32,
        profession_weight: f32,
        limit: i64,
    ) -> impl Future<Output = Result<Vec<(User, f64)>, Error>> + Send;

    fn get_pfp(
        &self,
        user_id: i32,
    ) -> impl Future<Output = Result<Option<(Vec<u8>, String)>, Error>> + Send;

    fn set_pfp(
        &self,
        user_id: i32,
        avatar_data: &[u8],
        mime_type: &str,
    ) -> impl Future<Output = Result<(), Error>> + Send;

    fn set_user_customized_description(
        &self,
        user_id: i32,
        description: &str,
    ) -> impl Future<Output = Result<(), Error>> + Send;
}
