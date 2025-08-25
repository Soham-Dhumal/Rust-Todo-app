
use leptos::*;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Todo {
    pub id: Uuid,
    pub text: String,
}

#[component]
pub fn App() -> impl IntoView {
    let (todos, set_todos) = create_signal::<Vec<Todo>>(vec![]);
    let (input, set_input) = create_signal(String::new());

    // fetch all on mount
    spawn_local(async move {
        if let Ok(list) = fetch_todos().await {
            set_todos.set(list);
        }
    });

    let add = move |_| {
        let text = input.get_untracked();
        if text.trim().is_empty() { return; }
        let set_todos = set_todos.clone();
        set_input.set(String::new());
        spawn_local(async move {
            if let Ok(todo) = create_todo(text).await {
                set_todos.update(|t| t.push(todo));
            }
        });
    };

    let delete_todo = move |id: Uuid| {
        let set_todos = set_todos.clone();
        spawn_local(async move {
            let _ = delete_todo(id).await;
            set_todos.update(|t| t.retain(|x| x.id != id));
        });
    };

    view! {
        <main class="container">
            <h1>"Rust Todo (Leptos + Axum + SQLite)"</h1>
            <div class="add">
                <input
                  placeholder="What needs to be done?"
                  prop:value=input
                  on:input=move |ev| set_input.set(event_target_value(&ev)) />
                <button on:click=add>"Add"</button>
            </div>

            <ul class="list">
                <For
                    each=move || todos.get()
                    key=|t| t.id
                    children=move |todo: Todo| {
                        let id = todo.id;
                        view! {
                            <li class="item">
                                <span>{todo.text.clone()}</span>
                                <button class="danger" on:click=move |_| delete_todo(id)>"Delete"</button>
                            </li>
                        }
                    }
                />
            </ul>
        </main>
    }
}

// --- Client fetch helpers ---
async fn fetch_todos() -> Result<Vec<Todo>, ()> {
    let resp = gloo_net::http::Request::get("/api/todos")
        .send().await.map_err(|_| ())?;
    resp.json::<Vec<Todo>>().await.map_err(|_| ())
}

async fn create_todo(text: String) -> Result<Todo, ()> {
    use serde_json::json;
    let resp = gloo_net::http::Request::post("/api/todos")
        .header("Content-Type", "application/json")
        .body(json!({ "text": text }).to_string())
        .send().await.map_err(|_| ())?;
    resp.json::<Todo>().await.map_err(|_| ())
}

async fn delete_todo(id: Uuid) -> Result<(), ()> {
    let _ = gloo_net::http::Request::delete(&format!("/api/todos/{}", id))
        .send().await.map_err(|_| ())?;
    Ok(())
}
