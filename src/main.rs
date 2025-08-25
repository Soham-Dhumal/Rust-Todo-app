
use axum::{routing::{get, post, delete}, Router, extract::{Path, State}, response::Html, Json};
use leptos::*;
use leptos_axum::LeptosRoutes;
use serde::{Deserialize, Serialize};
use sqlx::{sqlite::SqlitePoolOptions, SqlitePool};
use std::{net::SocketAddr, sync::Arc};
use tower_http::{cors::{Any, CorsLayer}, services::ServeDir};
use uuid::Uuid;

#[derive(Clone)]
struct AppState {
    db: SqlitePool,
}

#[derive(Debug, Serialize, Deserialize)]
struct Todo {
    id: Uuid,
    text: String,
}

#[derive(Debug, Deserialize)]
struct NewTodo { text: String }

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt().with_env_filter("info").init();

    // DB
    let db = SqlitePoolOptions::new()
        .max_connections(5)
        .connect("sqlite:todos.db").await?;
    sqlx::query(r#"CREATE TABLE IF NOT EXISTS todos (id TEXT PRIMARY KEY, text TEXT NOT NULL);"#)
        .execute(&db).await?;

    let state = Arc::new(AppState { db });

    // static assets (for client wasm/js produced by cargo-leptos)
    let assets = ServeDir::new("target/site");

    // Routes
    let app = Router::new()
        // API
        .route("/api/todos", get(list_todos).post(create_todo))
        .route("/api/todos/:id", delete(delete_todo))
        // Static site
        .nest_service("/", assets)
        // Leptos (not using SSR here, but keep route as fallback)
        .leptos_routes_with_handler(leptos_axum::generate_route_list(rust_todo_leptos_axum::App), get(index_fallback))
        .with_state(state)
        .layer(CorsLayer::new().allow_methods(Any).allow_origin(Any).allow_headers(Any));

    let addr: SocketAddr = "127.0.0.1:3000".parse()?;
    tracing::info!("Server running at http://{addr}");
    axum::Server::bind(&addr).serve(app.into_make_service()).await?;
    Ok(())
}

async fn index_fallback() -> Html<&'static str> {
    Html("<!doctype html><html><head><meta charset='utf-8'><meta name='viewport' content='width=device-width, initial-scale=1'><title>Rust Todo</title><script type='module'>import init from '/pkg/app.js'; init();</script><link rel='stylesheet' href='/assets/style.css'></head><body></body></html>")
}

// --------- API HANDLERS ---------
async fn list_todos(State(state): State<Arc<AppState>>) -> Json<Vec<Todo>> {
    let rows = sqlx::query_as::<_, (String, String)>("SELECT id, text FROM todos ORDER BY rowid DESC")
        .fetch_all(&state.db).await.unwrap_or_default();
    let list = rows.into_iter().filter_map(|(id, text)| {
        Uuid::parse_str(&id).ok().map(|id| Todo { id, text })
    }).collect::<Vec<_>>();
    Json(list)
}

async fn create_todo(State(state): State<Arc<AppState>>, Json(new): Json<NewTodo>) -> Json<Todo> {
    let todo = Todo { id: Uuid::new_v4(), text: new.text };
    let _ = sqlx::query("INSERT INTO todos (id, text) VALUES (?, ?)")
        .bind(todo.id.to_string())
        .bind(&todo.text)
        .execute(&state.db).await;
    Json(todo)
}

async fn delete_todo(State(state): State<Arc<AppState>>, Path(id): Path<String>) -> Json<bool> {
    let _ = sqlx::query("DELETE FROM todos WHERE id = ?")
        .bind(id)
        .execute(&state.db).await;
    Json(true)
}
