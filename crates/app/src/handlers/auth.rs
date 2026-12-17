use axum::{Json, extract::State, http::StatusCode};
use crate::{AppState, error::BackendError};
use std::sync::Arc;

#[derive(Debug, serde::Deserialize, sqlx::FromRow)]
pub struct UserLogin {
    username: String,
    password: String,
}

#[axum::debug_handler]
pub async fn login(
    State(state): State<Arc<AppState>>,
    Json(data): Json<UserLogin>,
) -> Result<StatusCode, BackendError> {
    let r = sqlx::query_as::<_, UserLogin>(
        "SELECT id, username, password FROM users WHERE username = $1;"
    )
    .bind(data.username)
    .fetch_optional(&state.pool).await?;

    let Some(record) = r else {
        return Ok(StatusCode::UNAUTHORIZED)
    };
    
    // todo: !
    Ok(if record.password == data.password {
        StatusCode::OK
    } else {
        StatusCode::UNAUTHORIZED
    })
}

#[derive(Debug, serde::Deserialize)]
pub struct UserRegister {
    username: String,
    email: String,
    password: String,
}

#[axum::debug_handler]
pub async fn register(
    State(state): State<Arc<AppState>>,
    Json(data): Json<UserRegister>,
) -> Result<StatusCode, BackendError> {
    let result = sqlx::query(
        "INSERT INTO users (username, email, password) VALUES ($1, $2, $3)"
    )
    .bind(data.username)
    .bind(data.email)
    .bind(data.password)
    .execute(&state.pool).await;

    match result {
        Ok(_) => {
            return Ok(StatusCode::CREATED) 
        },
        Err(sqlx::Error::Database(e)) if e.is_unique_violation() => {
            Ok(StatusCode::CONFLICT)
        },
        Err(e) => Err(e.into())
    }
}
