use crate::state;
use axum::extract::{Json, State};
use serde::Deserialize;
use serde_json::{Value, json};
use std::sync::Arc;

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
        Err(e) => json!({
            "error": e.to_string(),
        }),
    };
    Json(res)
}
