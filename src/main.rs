mod appstate;
mod auth;
mod routes;
use axum::{
    Router,
    routing::{delete, get, patch, post},
};
use axum_extra::routing::RouterExt;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::{OpenApi, ToSchema};
use utoipa_swagger_ui::SwaggerUi;

use crate::routes::*;
use crate::{appstate::AppState, auth::Claims};

#[tokio::main]
async fn main() {
    let state = AppState::new();

    let app = Router::new()
        .merge(
            SwaggerUi::new("/") // Path where UI is served
                .url("/api-docs/openapi.json", ApiDoc::openapi()), // OpenAPI spec location
        )
        .fallback(get(fallback_handler))
        .route_with_tsr("/get", get(get_task))
        .route_with_tsr("/add", post(add_task))
        .route_with_tsr("/delete", delete(remove_task))
        .route_with_tsr("/replace", patch(replace_task))
        .route_with_tsr("/register", post(register_user))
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

#[derive(OpenApi)]
#[openapi(
    info(
        title = "CRUD API",
        version = "1.0.0",
        description = "A CRUD API with JWT authentication",
        contact(
            name = "API Support",
            url = "https://example.com",
            email = "support@example.com"
        )
    ),
    servers(
        (url = "http://localhost:3000", description = "Local server"),
    ),
    paths(
        routes::get_task,
        routes::add_task,
        routes::remove_task,
        routes::replace_task,
        routes::register_user,
    ),
    components(
        schemas(
            RegisterRequest,
            TodoItem,
            Claims,
        )
    ),
    tags(
        (name = "Authentication", description = "User authentication endpoints"),
        (name = "Tasks", description = "Task management endpoints")
    )
)]
struct ApiDoc;

#[derive(Debug, Serialize, Deserialize, ToSchema, Clone)]
pub struct TodoItem {
    pub is_done: bool,
    #[schema(example = "Buy groceries")]
    pub name: String,
    #[schema(example = "Milk, eggs, bread")]
    pub description: String,
    pub date_added: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
struct RegisterRequest {
    #[schema(example = "john_doe")]
    username: String,
}
