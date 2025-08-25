
use leptos::*;
use rust_todo_leptos_axum::App;

pub fn main() {
    console_error_panic_hook::set_once();
    mount_to_body(|| view! { <App/> });
}
