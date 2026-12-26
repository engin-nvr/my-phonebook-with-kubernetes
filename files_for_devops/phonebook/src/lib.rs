use std::env;

use askama::Template;
use axum::{
    Router,
    http::StatusCode,
    response::{Html, IntoResponse, Response},
};
use sqlx::{
    MySqlPool,
    mysql::{MySqlConnectOptions, MySqlPoolOptions},
};

pub struct AppError(Box<dyn std::error::Error + Send + Sync>);

impl<E: Into<Box<dyn std::error::Error + Send + Sync>>> From<E> for AppError {
    fn from(error: E) -> Self {
        Self(error.into())
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        eprintln!("request failed: {}", self.0);
        (StatusCode::INTERNAL_SERVER_ERROR, "Internal error").into_response()
    }
}

pub type Page = Result<Html<String>, AppError>;

pub fn page(template: impl Template) -> Page {
    Ok(Html(template.render()?))
}

/// Connects on first use, so the search service can start before MySQL.
pub fn pool() -> MySqlPool {
    let var = |name: &str| env::var(name).unwrap_or_else(|_| panic!("{name} is not set"));
    let options = MySqlConnectOptions::new()
        .host(&var("MYSQL_DATABASE_HOST"))
        .username(&var("MYSQL_USER"))
        .password(&var("MYSQL_PASSWORD"))
        .database(&var("MYSQL_DATABASE"));
    MySqlPoolOptions::new()
        .max_connections(5)
        .connect_lazy_with(options)
}

/// "ada o'neil" becomes "Ada O'Neil".
pub fn title(text: &str) -> String {
    let mut start = true;
    text.trim()
        .chars()
        .flat_map(|c| {
            let upper = start;
            start = !c.is_alphabetic();
            if upper {
                c.to_uppercase().collect::<Vec<_>>()
            } else {
                c.to_lowercase().collect()
            }
        })
        .collect()
}

pub async fn serve(app: Router) {
    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080")
        .await
        .expect("bind port 8080");
    // PID 1 in a container ignores SIGTERM unless it is handled.
    let mut stop = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        .expect("signal handler");
    axum::serve(listener, app)
        .with_graceful_shutdown(async move {
            stop.recv().await;
        })
        .await
        .expect("server");
}

#[cfg(test)]
mod tests {
    #[test]
    fn title_case() {
        assert_eq!(super::title(" ada o'neil ŞULE "), "Ada O'Neil Şule");
    }
}
