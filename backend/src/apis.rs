use crate::state;
use crate::state::{Backend, Credentials};
use crate::traits::db_traits::DBTraits;
use axum::{Json, extract::State, http::StatusCode, response::IntoResponse};
use axum_login::AuthSession;
use serde::Deserialize;
use serde_json::{Value, json};
use std::sync::Arc;
use tracing::warn;

#[derive(Deserialize)]
pub struct CreateUser {
    email: String,
    password: String,
    nickname: String,
}

pub async fn sign_up(
    State(state): State<Arc<state::State>>,
    Json(create_user): Json<CreateUser>,
) -> Json<Value> {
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
    Json(res)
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
    if auth_session.user.is_none() {
        return (
            StatusCode::UNAUTHORIZED,
            Json(json!({"error": "Not logged in"})),
        )
            .into_response();
    }
    let prompt = match req["prompt"].as_str() {
        Some(p) => p,
        None => {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({"error": "Field 'prompt' is missing"})),
            )
                .into_response();
        }
    };
    match state.llm.get_chat(prompt).await {
        Ok(resp) => Json(json!({"resp": resp})).into_response(),
        Err(e) => {
            warn!("Error occurred in get_chat: {}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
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
