use askama::Template;
use axum::{Form, Router, extract::State, routing::get};
use phonebook::{Page, page, pool, serve, title};
use serde::Deserialize;
use sqlx::MySqlPool;

#[derive(Template)]
#[template(path = "search.html")]
struct Search {
    result: Option<(String, Vec<(String, String)>)>,
}

#[derive(Deserialize)]
struct Query {
    username: String,
}

async fn form() -> Page {
    page(Search { result: None })
}

async fn search(State(db): State<MySqlPool>, Form(query): Form<Query>) -> Page {
    let mut persons: Vec<(String, String)> =
        sqlx::query_as("SELECT name, number FROM phonebook WHERE name LIKE ?")
            .bind(format!("%{}%", query.username.trim()))
            .fetch_all(&db)
            .await?;
    for (name, _) in &mut persons {
        *name = title(name);
    }
    page(Search {
        result: Some((query.username, persons)),
    })
}

#[tokio::main]
async fn main() {
    let routes = get(form).post(search);
    // /result is the path used by the Ingress.
    serve(
        Router::new()
            .route("/", routes.clone())
            .route("/result", routes)
            .with_state(pool()),
    )
    .await;
}
