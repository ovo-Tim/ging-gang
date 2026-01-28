use crate::auth::ChatMessage;
use crate::friend_request::SendFriendRequestOutcome;
use crate::get_user_description::{GetUserDescription, GetUserDescriptionState};
use crate::state;
use crate::state::WsEvent;
use crate::state::{Backend, Credentials};
use crate::traits::db_traits::DBTraits;
use axum::extract::Query;
use axum::{
    Json,
    extract::{ConnectInfo, Multipart, Path, State},
    http::{StatusCode, header},
    response::IntoResponse,
};
use axum_login::AuthSession;
use serde::Deserialize;
use serde_json::{Value, json};
use std::net::SocketAddr;
use std::sync::Arc;
use tracing::warn;

#[derive(Deserialize)]
pub struct CreateUser {
    email: String,
    password: String,
    nickname: String,
}

#[derive(Deserialize)]
pub struct SendMessageRequest {
    receiver_id: i32,
    content: String,
}

#[derive(Deserialize)]
pub struct GetHistoryRequest {
    target_user_id: i32,
    last_message_id: Option<i64>,
    limit: Option<i64>,
}

#[derive(Deserialize)]
pub struct MarkReadRequest {
    sender_id: i32,
}

#[derive(Deserialize)]
pub struct SimilarFriendsQuery {
    pub limit: Option<i64>,
    pub main_weight: Option<f32>,
    pub personality_weight: Option<f32>,
    pub hobbies_weight: Option<f32>,
    pub profession_weight: Option<f32>,
}

#[derive(Deserialize)]
pub struct FriendRequestTarget {
    pub target_user_id: i32,
}

#[derive(Deserialize)]
pub struct FriendActionUser {
    pub user_id: i32,
}

#[derive(Deserialize)]
pub struct SetCustomizedDescriptionRequest {
    pub description: String,
}

pub async fn sign_up(
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    State(state): State<Arc<state::State>>,
    Json(create_user): Json<CreateUser>,
) -> impl IntoResponse {
    // Check rate limit based on IP address
    let ip_address = addr.ip().to_string();
    match state.registration_rate_limiter.check_rate_limit(&ip_address) {
        Ok(_) => {},
        Err(e) => {
            return (
                StatusCode::TOO_MANY_REQUESTS,
                Json(json!({"error": e.to_string()})),
            )
                .into_response();
        }
    }

    let user = state
        .db
        .create_user(
            &create_user.email,
            &create_user.password,
            &create_user.nickname,
        )
        .await;
    let res = match user {
        Ok(user_id) => json!({"user_id": user_id,}),
        Err(e) => {
            let mut err_info = format!("Error Type: {}.", e.to_string());
            if let Some(e) = e.as_db_error() {
                err_info.push_str(&format!("\n DB error msg: {}", &e.to_string()));
            }
            json!({
                "error": err_info,
            })
        }
    };
    (StatusCode::OK, Json(res)).into_response()
}

#[derive(Deserialize)]
pub struct LoginRequest {
    email: String,
    password: String,
}

pub async fn login(
    mut auth_session: AuthSession<Backend>,
    Json(req): Json<LoginRequest>,
) -> impl IntoResponse {
    let creds = Credentials {
        email: req.email,
        password: req.password,
    };

    // STEP 1: Verify credentials via the Backend::authenticate method defined above.
    let user = match auth_session.authenticate(creds).await {
        Ok(Some(user)) => user,
        Ok(None) => {
            return (
                StatusCode::UNAUTHORIZED,
                Json(json!({"error": "Wrong email or password"})),
            )
                .into_response();
        }
        Err(_) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({"error": "Db error"})),
            )
                .into_response();
        }
    };

    // STEP 2: Create the Session.
    // This generates a unique Session ID, stores it in the session store (cookie/db),
    // and attaches the User ID to that session.
    if auth_session.login(&user).await.is_err() {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"error": "Failed to create session"})),
        )
            .into_response();
    }

    // Success: The client will receive a 'Set-Cookie' header containing the Session ID.
    (
        StatusCode::OK,
        Json(json!({ "msg": "Login success", "user": user })),
    )
        .into_response()
}

pub async fn logout(mut auth_session: AuthSession<Backend>) -> impl IntoResponse {
    // This clears the session data and instructs the client to delete the session cookie.
    auth_session.logout().await.ok();
    (StatusCode::OK, Json(json!({ "msg": "Logout success" })))
}

pub async fn get_chat(
    State(state): State<Arc<state::State>>,
    auth_session: AuthSession<Backend>,
    Json(req): Json<Value>,
) -> impl IntoResponse {
    let user = match auth_session.user {
        Some(u) => u,
        None => {
            return (
                StatusCode::UNAUTHORIZED,
                Json(json!({"error": "Not logged in"})),
            )
                .into_response();
        }
    };

    let messages = match extract_messages_from_request(&req) {
        Ok(msgs) => msgs,
        Err(err) => return err.into_response(),
    };

    match state.llm.get_chat(user.id, messages).await {
        Ok(resp) => Json(json!({"resp": resp})).into_response(),
        Err(e) => {
            warn!("Error occurred in get_chat: {}", e);
            let status = if e.downcast_ref::<crate::rate_limiter::RateLimitError>().is_some() {
                StatusCode::TOO_MANY_REQUESTS
            } else {
                StatusCode::INTERNAL_SERVER_ERROR
            };
            (
                status,
                Json(json!({"error": e.to_string()})),
            )
                .into_response()
        }
    }
}

pub async fn get_user_description(
    State(state): State<Arc<state::State>>,
    auth_session: AuthSession<Backend>,
    Json(req): Json<Value>,
) -> impl IntoResponse {
    let user = match auth_session.user {
        Some(u) => u,
        None => {
            return (
                StatusCode::UNAUTHORIZED,
                Json(json!({"error": "Not logged in"})),
            )
                .into_response();
        }
    };

    let messages = match extract_messages_from_request(&req) {
        Ok(msgs) => msgs,
        Err(err) => return err.into_response(),
    };

    let get_desc = GetUserDescription::new(&state.config.get_user_description_config);

    match get_desc
        .get_description(user.id, messages, Arc::clone(&state))
        .await
    {
        Ok(GetUserDescriptionState::Outputting(reply)) => (
            StatusCode::OK,
            Json(json!({
                "state": "Outputing",
                "output": reply,
                "finished": false
            })),
        )
            .into_response(),
        Ok(GetUserDescriptionState::Finished(output)) => (
            StatusCode::OK,
            Json(json!({
                "state": "Finished",
                "output": output,
                "finished": true
            })),
        )
            .into_response(),
        Err(e) => {
            warn!("Error in get_user_description: {}", e);
            let status = if e.downcast_ref::<crate::rate_limiter::RateLimitError>().is_some() {
                StatusCode::TOO_MANY_REQUESTS
            } else {
                StatusCode::INTERNAL_SERVER_ERROR
            };
            (
                status,
                Json(json!({"error": e.to_string()})),
            )
                .into_response()
        }
    }
}

pub async fn get_me(auth_session: AuthSession<Backend>) -> impl IntoResponse {
    // Because the 'AuthSession' middleware runs before this handler,
    // 'auth_session.user' will already be populated if a valid Session ID cookie was sent.
    match auth_session.user {
        Some(user) => Json(json!({ "user": user })).into_response(),
        None => (StatusCode::UNAUTHORIZED, "error: Not logged in").into_response(),
    }
}

pub async fn send_text_message(
    State(state): State<Arc<crate::state::State>>,
    auth_session: AuthSession<Backend>,
    Json(req): Json<SendMessageRequest>,
) -> impl IntoResponse {
    let user = match auth_session.user {
        Some(u) => u,
        None => {
            return (
                StatusCode::UNAUTHORIZED,
                Json(json!({"error": "Not logged in"})),
            )
                .into_response();
        }
    };

    let is_friend = match state.db.check_is_friend(user.id, req.receiver_id).await {
        Ok(res) => res,
        Err(e) => {
            warn!("Friend check failed: {}", e);
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({"error": "Db Error"})),
            )
                .into_response();
        }
    };

    if !is_friend {
        return (
            StatusCode::FORBIDDEN,
            Json(json!({"error": "You are not friends with this user"})),
        )
            .into_response();
    }

    match state
        .db
        .create_text_message(user.id, req.receiver_id, &req.content)
        .await
    {
        Ok(msg_id) => {
            let msg_obj = ChatMessage {
                message_id: msg_id,
                sender_id: user.id,
                receiver_id: req.receiver_id,
                content: req.content.clone(),
                message_type: "text".to_string(),
                created_at: chrono::Local::now().naive_local(),
                is_read: false,
            };

            try_push_message(&state, req.receiver_id, msg_obj).await;
            (
                StatusCode::OK,
                Json(json!({"msg": "Sent success", "message_id": msg_id})),
            )
                .into_response()
        }
        Err(e) => {
            warn!("Send text failed: {}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({"error": "Database error"})),
            )
                .into_response()
        }
    }
}

pub async fn send_image_message(
    State(state): State<Arc<crate::state::State>>,
    auth_session: AuthSession<Backend>,
    mut multipart: Multipart,
) -> impl IntoResponse {
    let user = match auth_session.user {
        Some(u) => u,
        None => {
            return (
                StatusCode::UNAUTHORIZED,
                Json(json!({"error": "Not logged in"})),
            )
                .into_response();
        }
    };

    let mut receiver_id: Option<i32> = None;
    let mut image_data: Option<Vec<u8>> = None;
    let mut mime_type: String = "application/octet-stream".to_string();

    while let Some(field) = multipart.next_field().await.unwrap_or(None) {
        let name = field.name().unwrap_or("").to_string();
        if name == "receiver_id" {
            if let Ok(val) = field.text().await {
                receiver_id = val.parse::<i32>().ok();
            }
        } else if name == "image" {
            if let Some(ct) = field.content_type() {
                mime_type = ct.to_string();
            }
            if let Ok(bytes) = field.bytes().await {
                image_data = Some(bytes.to_vec());
            }
        }
    }

    let receiver_id = match receiver_id {
        Some(id) => id,
        None => {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({"error": "Missing receiver_id"})),
            )
                .into_response();
        }
    };

    let image_data = match image_data {
        Some(data) => data,
        None => {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({"error": "Missing image file"})),
            )
                .into_response();
        }
    };

    match state.db.check_is_friend(user.id, receiver_id).await {
        Ok(true) => {}
        Ok(false) => {
            return (
                StatusCode::FORBIDDEN,
                Json(json!({"error": "You are not friends"})),
            )
                .into_response();
        }
        Err(_) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({"error": "Db Error"})),
            )
                .into_response();
        }
    };

    match state
        .db
        .create_image_message(user.id, receiver_id, &image_data, &mime_type)
        .await
    {
        Ok(msg_id) => {
            let msg_obj = ChatMessage {
                message_id: msg_id,
                sender_id: user.id,
                receiver_id: receiver_id,
                content: "[Image]".to_string(),
                message_type: "image".to_string(),
                created_at: chrono::Local::now().naive_local(),
                is_read: false,
            };

            try_push_message(&state, receiver_id, msg_obj).await;
            (
                StatusCode::OK,
                Json(json!({"msg": "Image sent", "message_id": msg_id})),
            )
                .into_response()
        }
        Err(e) => {
            warn!("Send image failed: {}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({"error": "Database error"})),
            )
                .into_response()
        }
    }
}

pub async fn get_chat_image(
    State(state): State<Arc<crate::state::State>>,
    auth_session: AuthSession<Backend>,
    Path(msg_id): Path<i64>,
) -> impl IntoResponse {
    let user = match auth_session.user {
        Some(u) => u,
        None => return (StatusCode::UNAUTHORIZED, "Not logged in").into_response(),
    };

    match state.db.get_chat_image(msg_id, user.id).await {
        Ok(Some((data, mime))) => axum::response::Response::builder()
            .status(StatusCode::OK)
            .header(header::CONTENT_TYPE, mime)
            .header(header::CACHE_CONTROL, "private, max-age=3600")
            .body(axum::body::Body::from(data))
            .unwrap()
            .into_response(),
        Ok(None) => (StatusCode::NOT_FOUND, "Image not found").into_response(),
        Err(e) => {
            warn!("Get image failed: {}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, "Database error").into_response()
        }
    }
}

pub async fn get_default_pfp() -> impl IntoResponse {
    match tokio::fs::read("resource/default_pfp.jpeg").await {
        Ok(data) => axum::response::Response::builder()
            .status(StatusCode::OK)
            .header(header::CONTENT_TYPE, "image/jpeg")
            .header(header::CACHE_CONTROL, "public, max-age=3600")
            .body(axum::body::Body::from(data))
            .unwrap()
            .into_response(),
        Err(e) => {
            warn!("Failed to read default pfp: {}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Failed to load default profile picture",
            )
                .into_response()
        }
    }
}

pub async fn get_pfp(
    State(state): State<Arc<crate::state::State>>,
    Path(user_id): Path<i32>,
) -> impl IntoResponse {
    match state.db.get_pfp(user_id).await {
        Ok(Some((data, mime))) => axum::response::Response::builder()
            .status(StatusCode::OK)
            .header(header::CONTENT_TYPE, mime)
            .header(header::CACHE_CONTROL, "public, max-age=3600")
            .body(axum::body::Body::from(data))
            .unwrap()
            .into_response(),
        Ok(None) => {
            // Return default pfp if user doesn't have one
            match tokio::fs::read("resource/default_pfp.jpeg").await {
                Ok(data) => axum::response::Response::builder()
                    .status(StatusCode::OK)
                    .header(header::CONTENT_TYPE, "image/jpeg")
                    .header(header::CACHE_CONTROL, "public, max-age=3600")
                    .body(axum::body::Body::from(data))
                    .unwrap()
                    .into_response(),
                Err(e) => {
                    warn!("Failed to read default pfp: {}", e);
                    (
                        StatusCode::INTERNAL_SERVER_ERROR,
                        "Failed to load profile picture",
                    )
                        .into_response()
                }
            }
        }
        Err(e) => {
            warn!("Get pfp failed: {}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, "Database error").into_response()
        }
    }
}

pub async fn edit_pfp(
    State(state): State<Arc<crate::state::State>>,
    auth_session: AuthSession<Backend>,
    mut multipart: Multipart,
) -> impl IntoResponse {
    let user = match auth_session.user {
        Some(u) => u,
        None => {
            return (
                StatusCode::UNAUTHORIZED,
                Json(json!({"error": "Not logged in"})),
            )
                .into_response();
        }
    };

    let mut image_data: Option<Vec<u8>> = None;
    let mut mime_type: String = "application/octet-stream".to_string();

    while let Some(field) = multipart.next_field().await.unwrap_or(None) {
        let name = field.name().unwrap_or("").to_string();
        if name == "image" {
            if let Some(ct) = field.content_type() {
                mime_type = ct.to_string();
            }
            if let Ok(bytes) = field.bytes().await {
                image_data = Some(bytes.to_vec());
            }
        }
    }

    let image_data = match image_data {
        Some(data) => data,
        None => {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({"error": "Missing image file"})),
            )
                .into_response();
        }
    };

    // Validate mime type is an image
    if !mime_type.starts_with("image/") {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({"error": "File must be an image"})),
        )
            .into_response();
    }

    match state.db.set_pfp(user.id, &image_data, &mime_type).await {
        Ok(_) => (
            StatusCode::OK,
            Json(json!({"msg": "Profile picture updated"})),
        )
            .into_response(),
        Err(e) => {
            warn!("Set pfp failed: {}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({"error": "Database error"})),
            )
                .into_response()
        }
    }
}

pub async fn get_chat_history(
    State(state): State<Arc<crate::state::State>>,
    auth_session: AuthSession<Backend>,
    Query(req): Query<GetHistoryRequest>,
) -> impl IntoResponse {
    let user = match auth_session.user {
        Some(u) => u,
        None => {
            return (
                StatusCode::UNAUTHORIZED,
                Json(json!({"error": "Not logged in"})),
            )
                .into_response();
        }
    };

    let limit = req.limit.unwrap_or(20);

    match state
        .db
        .get_chat_history(user.id, req.target_user_id, req.last_message_id, limit)
        .await
    {
        Ok(messages) => {
            let next_cursor = messages.last().map(|m| m.message_id);
            (
                StatusCode::OK,
                Json(json!({
                    "messages": messages,
                    "next_cursor": next_cursor
                })),
            )
                .into_response()
        }
        Err(e) => {
            warn!("History error: {}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({"error": "Db error"})),
            )
                .into_response()
        }
    }
}

pub async fn mark_chat_read(
    State(state): State<Arc<crate::state::State>>,
    auth_session: AuthSession<Backend>,
    Query(req): Query<MarkReadRequest>,
) -> impl IntoResponse {
    let user = match auth_session.user {
        Some(u) => u,
        None => return (StatusCode::UNAUTHORIZED, "Not logged in").into_response(),
    };

    match state.db.mark_messages_read(user.id, req.sender_id).await {
        Ok(_) => (StatusCode::OK, Json(json!({"msg": "Marked as read"}))).into_response(),
        Err(e) => {
            warn!("Mark read error: {}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({"error": "Db error"})),
            )
                .into_response()
        }
    }
}

pub async fn get_unread_summary(
    State(state): State<Arc<crate::state::State>>,
    auth_session: AuthSession<Backend>,
) -> impl IntoResponse {
    let user = match auth_session.user {
        Some(u) => u,
        None => return (StatusCode::UNAUTHORIZED, "Not logged in").into_response(),
    };

    match state.db.get_unread_counts(user.id).await {
        Ok(counts) => {
            let map: serde_json::Map<String, serde_json::Value> = counts
                .into_iter()
                .map(|(sender_id, count)| (sender_id.to_string(), json!(count)))
                .collect();

            (StatusCode::OK, Json(json!({ "unread": map }))).into_response()
        }
        Err(e) => {
            warn!("Unread count error: {}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, "Db error").into_response()
        }
    }
}

pub async fn get_friend_list(
    State(state): State<Arc<crate::state::State>>,
    auth_session: AuthSession<Backend>,
) -> impl IntoResponse {
    let user = match auth_session.user {
        Some(u) => u,
        None => {
            return (
                StatusCode::UNAUTHORIZED,
                Json(json!({"error": "Not logged in"})),
            )
                .into_response();
        }
    };

    match state.db.get_friend_list(user.id).await {
        Ok(friends) => (StatusCode::OK, Json(json!({ "friends": friends }))).into_response(),
        Err(e) => {
            warn!("Get friend list error: {}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({"error": "Database error"})),
            )
                .into_response()
        }
    }
}

pub async fn get_pending_friends(
    State(state): State<Arc<crate::state::State>>,
    auth_session: AuthSession<Backend>,
) -> impl IntoResponse {
    let user = match auth_session.user {
        Some(u) => u,
        None => {
            return (
                StatusCode::UNAUTHORIZED,
                Json(json!({"error": "Not logged in"})),
            )
                .into_response();
        }
    };

    match state.db.get_pending_friends(user.id).await {
        Ok(pending) => (StatusCode::OK, Json(json!({ "pending": pending }))).into_response(),
        Err(e) => {
            warn!("Get pending friends error: {}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({"error": "Database error"})),
            )
                .into_response()
        }
    }
}

pub async fn get_sent_pending_friends(
    State(state): State<Arc<crate::state::State>>,
    auth_session: AuthSession<Backend>,
) -> impl IntoResponse {
    let user = match auth_session.user {
        Some(u) => u,
        None => {
            return (
                StatusCode::UNAUTHORIZED,
                Json(json!({"error": "Not logged in"})),
            )
                .into_response();
        }
    };

    match state.db.get_sent_pending_friends(user.id).await {
        Ok(sent_pending) => (StatusCode::OK, Json(json!({ "sent_pending": sent_pending }))).into_response(),
        Err(e) => {
            warn!("Get sent pending friends error: {}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({"error": "Database error"})),
            )
                .into_response()
        }
    }
}

pub async fn send_friend_request(
    State(state): State<Arc<crate::state::State>>,
    auth_session: AuthSession<Backend>,
    Json(req): Json<FriendRequestTarget>,
) -> impl IntoResponse {
    let user = match auth_session.user {
        Some(u) => u,
        None => {
            return (
                StatusCode::UNAUTHORIZED,
                Json(json!({"error": "Not logged in"})),
            )
                .into_response();
        }
    };

    match state
        .db
        .send_friend_request(user.id, req.target_user_id)
        .await
    {
        Ok(SendFriendRequestOutcome::Sent) => {
            (StatusCode::OK, Json(json!({"msg": "Friend request sent"}))).into_response()
        }
        Ok(SendFriendRequestOutcome::SelfAdd) => (
            StatusCode::BAD_REQUEST,
            Json(json!({"error": "Cannot send friend request to yourself"})),
        )
            .into_response(),
        Ok(SendFriendRequestOutcome::TargetNotFound) => (
            StatusCode::NOT_FOUND,
            Json(json!({"error": "User not found"})),
        )
            .into_response(),
        Ok(SendFriendRequestOutcome::AlreadyFriends) => (
            StatusCode::CONFLICT,
            Json(json!({"error": "Already friends with this user"})),
        )
            .into_response(),
        Ok(SendFriendRequestOutcome::AlreadyPending) => (
            StatusCode::CONFLICT,
            Json(json!({"error": "Friend request already pending"})),
        )
            .into_response(),
        Ok(SendFriendRequestOutcome::Blocked) => (
            StatusCode::CONFLICT,
            Json(json!({"error": "Cannot send request; user is blocked"})),
        )
            .into_response(),
        Err(e) => {
            warn!("Send friend request error: {}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({"error": "Database error"})),
            )
                .into_response()
        }
    }
}

pub async fn accept_friend_request(
    State(state): State<Arc<crate::state::State>>,
    auth_session: AuthSession<Backend>,
    Json(req): Json<FriendActionUser>,
) -> impl IntoResponse {
    let user = match auth_session.user {
        Some(u) => u,
        None => {
            return (
                StatusCode::UNAUTHORIZED,
                Json(json!({"error": "Not logged in"})),
            )
                .into_response();
        }
    };

    match state.db.accept_friend_request(user.id, req.user_id).await {
        Ok(true) => (
            StatusCode::OK,
            Json(json!({"msg": "Friend request accepted"})),
        )
            .into_response(),
        Ok(false) => (
            StatusCode::NOT_FOUND,
            Json(json!({"error": "No pending friend request with this user"})),
        )
            .into_response(),
        Err(e) => {
            warn!("Accept friend request error: {}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({"error": "Database error"})),
            )
                .into_response()
        }
    }
}

pub async fn deny_friend_request(
    State(state): State<Arc<crate::state::State>>,
    auth_session: AuthSession<Backend>,
    Json(req): Json<FriendActionUser>,
) -> impl IntoResponse {
    let user = match auth_session.user {
        Some(u) => u,
        None => {
            return (
                StatusCode::UNAUTHORIZED,
                Json(json!({"error": "Not logged in"})),
            )
                .into_response();
        }
    };

    match state.db.deny_friend_request(user.id, req.user_id).await {
        Ok(true) => (
            StatusCode::OK,
            Json(json!({"msg": "Friend request denied"})),
        )
            .into_response(),
        Ok(false) => (
            StatusCode::NOT_FOUND,
            Json(json!({"error": "No pending friend request with this user"})),
        )
            .into_response(),
        Err(e) => {
            warn!("Deny friend request error: {}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({"error": "Database error"})),
            )
                .into_response()
        }
    }
}

pub async fn block_friend(
    State(state): State<Arc<crate::state::State>>,
    auth_session: AuthSession<Backend>,
    Json(req): Json<FriendActionUser>,
) -> impl IntoResponse {
    let user = match auth_session.user {
        Some(u) => u,
        None => {
            return (
                StatusCode::UNAUTHORIZED,
                Json(json!({"error": "Not logged in"})),
            )
                .into_response();
        }
    };

    match state.db.block_user(user.id, req.user_id).await {
        Ok(true) => (
            StatusCode::OK,
            Json(json!({"msg": "User blocked successfully"})),
        )
            .into_response(),
        Ok(false) => (
            StatusCode::BAD_REQUEST,
            Json(json!({"error": "Cannot block yourself or user not found"})),
        )
            .into_response(),
        Err(e) => {
            warn!("Block user error: {}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({"error": "Database error"})),
            )
                .into_response()
        }
    }
}

pub async fn unblock_friend(
    State(state): State<Arc<crate::state::State>>,
    auth_session: AuthSession<Backend>,
    Json(req): Json<FriendActionUser>,
) -> impl IntoResponse {
    let user = match auth_session.user {
        Some(u) => u,
        None => {
            return (
                StatusCode::UNAUTHORIZED,
                Json(json!({"error": "Not logged in"})),
            )
                .into_response();
        }
    };

    match state.db.unblock_user(user.id, req.user_id).await {
        Ok(true) => (
            StatusCode::OK,
            Json(json!({"msg": "User unblocked successfully"})),
        )
            .into_response(),
        Ok(false) => (
            StatusCode::BAD_REQUEST,
            Json(json!({"error": "User was not blocked or not found"})),
        )
            .into_response(),
        Err(e) => {
            warn!("Unblock user error: {}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({"error": "Database error"})),
            )
                .into_response()
        }
    }
}

pub async fn get_blocked_users(
    State(state): State<Arc<crate::state::State>>,
    auth_session: AuthSession<Backend>,
) -> impl IntoResponse {
    let user = match auth_session.user {
        Some(u) => u,
        None => {
            return (
                StatusCode::UNAUTHORIZED,
                Json(json!({"error": "Not logged in"})),
            )
                .into_response();
        }
    };

    match state.db.get_blocked_users(user.id).await {
        Ok(blocked) => (StatusCode::OK, Json(json!({ "blocked": blocked }))).into_response(),
        Err(e) => {
            warn!("Get blocked users error: {}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({"error": "Database error"})),
            )
                .into_response()
        }
    }
}

pub async fn get_blocked_by_users(
    State(state): State<Arc<crate::state::State>>,
    auth_session: AuthSession<Backend>,
) -> impl IntoResponse {
    let user = match auth_session.user {
        Some(u) => u,
        None => {
            return (
                StatusCode::UNAUTHORIZED,
                Json(json!({"error": "Not logged in"})),
            )
                .into_response();
        }
    };

    match state.db.get_blocked_by_users(user.id).await {
        Ok(blocked_by) => (StatusCode::OK, Json(json!({ "blocked_by": blocked_by }))).into_response(),
        Err(e) => {
            warn!("Get blocked by users error: {}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({"error": "Database error"})),
            )
                .into_response()
        }
    }
}

pub async fn get_similar_friends(
    State(state): State<Arc<crate::state::State>>,
    auth_session: AuthSession<Backend>,
    Query(params): Query<SimilarFriendsQuery>,
) -> impl IntoResponse {
    let user = match auth_session.user {
        Some(u) => u,
        None => {
            return (
                StatusCode::UNAUTHORIZED,
                Json(json!({"error": "Not logged in"})),
            )
                .into_response();
        }
    };

    let limit = params.limit.unwrap_or(20).clamp(1, 100);
    let main_weight = params.main_weight.unwrap_or(1.0).max(0.0);
    let personality_weight = params.personality_weight.unwrap_or(0.5).max(0.0);
    let hobbies_weight = params.hobbies_weight.unwrap_or(0.5).max(0.0);
    let profession_weight = params.profession_weight.unwrap_or(0.5).max(0.0);

    match state
        .db
        .find_similar_users(
            user.id,
            main_weight,
            personality_weight,
            hobbies_weight,
            profession_weight,
            limit as i64,
        )
        .await
    {
        Ok(results) => {
            let payload: Vec<Value> = results
                .into_iter()
                .map(|(mut u, distance)| {
                    // Email is not selected in the similarity query; keep it empty.
                    u.email = String::new();
                    json!({
                        "user": u,
                        "distance": distance,
                    })
                })
                .collect();

            (StatusCode::OK, Json(json!({ "results": payload }))).into_response()
        }
        Err(e) => {
            warn!("Get similar friends error: {:?}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({"error": "Database error"})),
            )
                .into_response()
        }
    }
}

pub async fn set_customized_description(
    State(state): State<Arc<crate::state::State>>,
    auth_session: AuthSession<Backend>,
    Json(req): Json<SetCustomizedDescriptionRequest>,
) -> impl IntoResponse {
    let user = match auth_session.user {
        Some(u) => u,
        None => {
            return (
                StatusCode::UNAUTHORIZED,
                Json(json!({"error": "Not logged in"})),
            )
                .into_response();
        }
    };

    match state
        .db
        .set_user_customized_description(user.id, &req.description)
        .await
    {
        Ok(_) => (
            StatusCode::OK,
            Json(json!({"msg": "Description updated successfully"})),
        )
            .into_response(),
        Err(e) => {
            warn!("Set customized description error: {}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({"error": "Database error"})),
            )
                .into_response()
        }
    }
}

fn extract_messages_from_request(req: &Value) -> Result<Vec<Value>, (StatusCode, Json<Value>)> {
    let msgs = req
        .get("messages")
        .and_then(|v| v.as_array())
        .ok_or_else(|| {
            (
                StatusCode::BAD_REQUEST,
                Json(json!({
                    "error": "Field 'messages' (array of {role, content}) is required"
                })),
            )
        })?;

    let mut built = Vec::with_capacity(msgs.len());
    for (idx, m) in msgs.iter().enumerate() {
        let role = m.get("role").and_then(|v| v.as_str());
        let content = m.get("content").and_then(|v| v.as_str());
        if role.is_none() || content.is_none() {
            return Err((
                StatusCode::BAD_REQUEST,
                Json(json!({
                    "error": format!(
                        "Invalid message at index {}: 'role' and 'content' are required",
                        idx
                    )
                })),
            ));
        }
        built.push(json!({
            "role": role.unwrap(),
            "content": content.unwrap(),
        }));
    }

    Ok(built)
}

async fn try_push_message(state: &Arc<crate::state::State>, receiver_id: i32, msg: ChatMessage) {
    let users = state.active_users.read().await;
    if let Some(tx) = users.get(&receiver_id) {
        let _ = tx.send(WsEvent::NewMessage(msg));
    }
}
