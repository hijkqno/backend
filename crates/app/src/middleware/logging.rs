use axum::{
    extract::{MatchedPath, Request}, middleware::Next
};
use tokio::time::Instant;

pub async fn log_handler(
    req: Request, 
    next: Next,
) -> axum::response::Response {
    let method = req.method().clone();
    let route = req
        .extensions()
        .get::<MatchedPath>()
        .map(|p| p.as_str().to_owned())
        .unwrap_or_default();
    let start = Instant::now();

    let response = next.run(req).await; // здесь работает хендлер

    let status = response.status();
    let ms = start.elapsed().as_millis();

    if status.is_server_error() {
        tracing::trace!(%method, route, %status, ms, "хендлер завершился с ошибкой");
    } else if status.is_client_error() {
        tracing::trace!(%method, route, %status, ms, "запрос отклонён");
    } else {
        tracing::trace!(%method, route, %status, ms, "хендлер отработал");
    }

    response
}
