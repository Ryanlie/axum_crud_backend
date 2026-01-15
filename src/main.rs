mod appstate;
mod auth;
mod routes;

use axum::{
    Router,
    routing::{delete, get, patch, post},
};
use axum_extra::routing::RouterExt;

use crate::appstate::AppState;
use crate::routes::*;

#[tokio::main]
async fn main() {
    let state = AppState::new();

    let app = Router::new()
        .fallback(get(fallback_handler))
        .route("/", get(home_page))
        .route_with_tsr("/get", get(get_task))
        .route_with_tsr("/add", post(add_task))
        .route_with_tsr("/delete", delete(remove_task))
        .route_with_tsr("/patch", patch(replace_task))
        .with_state(state);

    let listener_result = tokio::net::TcpListener::bind("localhost:3000").await;
    match listener_result {
        Ok(listener) => {
            println!(
                "Server running on address `{}`",
                listener.local_addr().unwrap()
            );
            axum::serve(listener, app).await.unwrap();
        }
        Err(e) => {
            println!("Server startup error: {}", e);
            return;
        }
    }
}
