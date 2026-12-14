use axum::{Form, extract::State, response::IntoResponse};

use super::AppState;
use std::sync::Arc;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    Database(#[from] sqlx::Error),

}

#[derive(Debug, serde::Deserialize, sqlx::FromRow)]
pub struct UserLogin {
    username: String,
    password: String,
}

impl IntoResponse for Error {
    fn into_response(self) -> axum::response::Response {
        format!("Oops, something went wrong").into_response()
    }
}

#[axum::debug_handler]
pub async fn login(
    State(state): State<Arc<AppState>>,
    Form(data): Form<UserLogin>,
) -> Result<String, Error> {
    let r = sqlx::query_as::<_, UserLogin>(
        "SELECT id, username, password FROM users WHERE username = $1;"
    )
    .bind(data.username)
    .fetch_optional(&state.pool).await?;

    let Some(record) = r else {
        return Ok(String::from("user not found"))
    };
    
    // todo: !
    Ok(if record.password == data.password {
        format!("yes")
    } else {
        format!("invalid password")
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
    Form(data): Form<UserRegister>,
) -> Result<String, Error> {
    let result = sqlx::query(
        "INSERT INTO users (username, email, password) VALUES ($1, $2, $3)"
    )
    .bind(data.username)
    .bind(data.email)
    .bind(data.password)
    .execute(&state.pool).await;

    match result {
        Ok(_) => {
            return Ok(String::from("created"))
        },
        Err(sqlx::Error::Database(e)) if e.is_unique_violation() => {
            Ok(String::from("пользователь уже есть"))
        },
        Err(e) => Err(e.into())
    }
}
