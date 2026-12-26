use askama::Template;
use axum::{Form, Router, extract::State, routing::get};
use phonebook::{Page, page, pool, serve, title};
use serde::Deserialize;
use sqlx::MySqlPool;

#[derive(Template)]
#[template(path = "index.html")]
struct Index;

#[derive(Template)]
#[template(path = "edit.html")]
struct Edit {
    action: &'static str,
    with_number: bool,
    outcome: Option<Result<String, &'static str>>,
}

#[derive(Deserialize)]
struct Person {
    username: String,
    phonenumber: String,
}

#[derive(Deserialize)]
struct Name {
    username: String,
}

fn check_name(name: &str) -> Result<(), &'static str> {
    match name.trim().chars().count() {
        0 => Err("Invalid input: Name can not be empty"),
        1..=100 => Ok(()),
        _ => Err("Invalid input: Name can not be longer than 100 characters"),
    }
}

fn check_number(number: &str) -> Result<(), &'static str> {
    if number.trim().is_empty() {
        Err("Invalid input: Phone number can not be empty")
    } else if !is_number(number) {
        Err("Invalid input: Phone number should be in numeric format")
    } else if number.len() > 100 {
        Err("Invalid input: Phone number can not be longer than 100 digits")
    } else {
        Ok(())
    }
}

fn is_number(text: &str) -> bool {
    text.bytes().all(|b| b.is_ascii_digit())
}

async fn find(db: &MySqlPool, name: &str) -> sqlx::Result<Option<i32>> {
    sqlx::query_scalar("SELECT id FROM phonebook WHERE name = ? LIMIT 1")
        .bind(name)
        .fetch_optional(db)
        .await
}

async fn add_form() -> Page {
    page(Edit {
        action: "save",
        with_number: true,
        outcome: None,
    })
}

async fn add(State(db): State<MySqlPool>, Form(person): Form<Person>) -> Page {
    let name = person.username.trim().to_lowercase();
    let mut valid = check_name(&name).and_then(|_| check_number(&person.phonenumber));
    if valid.is_ok() && is_number(&name) {
        valid = Err("Invalid input: Name of person should be text");
    }
    let outcome = match valid {
        Err(error) => Err(error),
        Ok(()) if find(&db, &name).await?.is_some() => {
            Ok(format!("Person with name {} already exists.", title(&name)))
        }
        Ok(()) => {
            sqlx::query("INSERT INTO phonebook (name, number) VALUES (?, ?)")
                .bind(&name)
                .bind(&person.phonenumber)
                .execute(&db)
                .await?;
            Ok(format!(
                "Person {} added to Phonebook successfully",
                title(&name)
            ))
        }
    };
    page(Edit {
        action: "save",
        with_number: true,
        outcome: Some(outcome),
    })
}

async fn update_form() -> Page {
    page(Edit {
        action: "update",
        with_number: true,
        outcome: None,
    })
}

async fn update(State(db): State<MySqlPool>, Form(person): Form<Person>) -> Page {
    let name = person.username.trim().to_lowercase();
    let outcome = match check_name(&name).and_then(|_| check_number(&person.phonenumber)) {
        Err(error) => Err(error),
        Ok(()) => match find(&db, &name).await? {
            None => Ok(format!("Person with name {} does not exist.", title(&name))),
            Some(id) => {
                sqlx::query("UPDATE phonebook SET number = ? WHERE id = ?")
                    .bind(&person.phonenumber)
                    .bind(id)
                    .execute(&db)
                    .await?;
                Ok(format!(
                    "Phone record of {} is updated successfully",
                    title(&name)
                ))
            }
        },
    };
    page(Edit {
        action: "update",
        with_number: true,
        outcome: Some(outcome),
    })
}

async fn delete_form() -> Page {
    page(Edit {
        action: "delete",
        with_number: false,
        outcome: None,
    })
}

async fn delete(State(db): State<MySqlPool>, Form(person): Form<Name>) -> Page {
    let name = person.username.trim().to_lowercase();
    let outcome = match check_name(&name) {
        Err(error) => Err(error),
        Ok(()) => match find(&db, &name).await? {
            None => Ok(format!(
                "Person with name {} does not exist, no need to delete.",
                title(&name)
            )),
            Some(id) => {
                sqlx::query("DELETE FROM phonebook WHERE id = ?")
                    .bind(id)
                    .execute(&db)
                    .await?;
                Ok(format!(
                    "Phone record of {} is deleted from the phonebook successfully",
                    title(&name)
                ))
            }
        },
    };
    page(Edit {
        action: "delete",
        with_number: false,
        outcome: Some(outcome),
    })
}

#[tokio::main]
async fn main() {
    let db = pool();
    // Exits when MySQL is not ready yet, Kubernetes restarts the container.
    sqlx::query(
        "CREATE TABLE IF NOT EXISTS phonebook(
            id INT NOT NULL AUTO_INCREMENT,
            name VARCHAR(100) NOT NULL,
            number VARCHAR(100) NOT NULL,
            PRIMARY KEY (id)
        ) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci",
    )
    .execute(&db)
    .await
    .expect("create table");

    let app = Router::new()
        .route("/", get(|| async { page(Index) }))
        .route("/add", get(add_form).post(add))
        .route("/update", get(update_form).post(update))
        .route("/delete", get(delete_form).post(delete))
        .with_state(db);
    serve(app).await;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validation() {
        assert!(check_name("  ").is_err());
        assert!(check_name(&"ş".repeat(100)).is_ok());
        assert!(check_name(&"x".repeat(101)).is_err());
        assert!(check_number("12a").is_err());
        assert!(check_number("0555").is_ok());
    }
}
