use crate::{
    TodoItem,
    appstate::*,
    auth::{Auth, authenticate, register},
};
use axum::{
    Json,
    extract::State,
    http::{HeaderMap, StatusCode},
    response::IntoResponse,
};
use serde_json::Value;

pub async fn fallback_handler() -> impl IntoResponse {
    StatusCode::NOT_FOUND
}

#[utoipa::path(
    get,
    path = "/get",
    responses(
        (status = 200, description = "TodoList retrieved successfully", body = TodoItem),
        (status = 400, description = "Malformed request body", body = String),
        (status = 401, description = "Unauthorized", body = String),
        (status = 500, description = "Internal server error", body = String),
    ),
    tag = "auth"
)]
pub async fn get_task(State(state): State<AppState>, headers: HeaderMap) -> impl IntoResponse {
    match authenticate(headers).await {
        Ok(_) => {}
        Err(e) => {
            return (StatusCode::UNAUTHORIZED, e).into_response();
        }
    };

    match state.todo_list.read() {
        Ok(list) => Json(list.clone()).into_response(),
        Err(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Failed to read list"),
        )
            .into_response(),
    }
}

#[utoipa::path(
    post,
    path = "/add",
    responses(
        (status = 200, description = "Todo item added successfully"),
        (status = 400, description = "Malformed request body", body = String),
        (status = 401, description = "Unauthorized", body = String),
        (status = 500, description = "Internal server error", body = String),
    ),
    tag = "auth"
)]
pub async fn add_task(
    State(mut state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<Value>,
) -> impl IntoResponse {
    match authenticate(headers).await {
        Ok(_) => {}
        Err(e) => {
            return (StatusCode::UNAUTHORIZED, e).into_response();
        }
    };

    let is_done = payload
        .get("isDone")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);

    let Some(name) = payload.get("name").and_then(|v| v.as_str()) else {
        return (StatusCode::BAD_REQUEST, format!("Cannot parse name")).into_response();
    };

    let Some(description) = payload.get("description").and_then(|v| v.as_str()) else {
        return (StatusCode::BAD_REQUEST, format!("Cannot parse description")).into_response();
    };

    let todo = TodoItem {
        is_done,
        name: name.to_owned(),
        description: description.to_owned(),
        date_added: chrono::Utc::now(),
    };

    match state.add_item(todo) {
        Ok(_) => (StatusCode::OK, format!("Ok")).into_response(),
        Err(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Error while adding todo item"),
        )
            .into_response(),
    }
}

#[utoipa::path(
    delete,
    path = "/delete",
    responses(
        (status = 200, description = "TodoList deleted successfully"),
        (status = 400, description = "Malformed request body", body = String),
        (status = 401, description = "Unauthorized", body = String),
        (status = 500, description = "Internal server error", body = String),
    ),
    tag = "auth"
)]
pub async fn remove_task(
    State(mut state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<Value>,
) -> impl IntoResponse {
    match authenticate(headers).await {
        Ok(_) => {}
        Err(e) => {
            return (StatusCode::UNAUTHORIZED, e).into_response();
        }
    };

    let Some(index) = payload
        .get("index")
        .and_then(|v| v.as_u64())
        .and_then(|v| usize::try_from(v).ok())
    else {
        return (StatusCode::BAD_REQUEST, "Cannot parse index as usize").into_response();
    };

    match state.remove(index) {
        Ok(_) => (StatusCode::OK, format!("Ok")).into_response(),
        Err(e) => (StatusCode::BAD_REQUEST, format!("Malformed request: {}", e)).into_response(),
    }
}

#[utoipa::path(
    patch,
    path = "/replace",
    responses(
        (status = 200, description = "TodoList deleted successfully"),
        (status = 400, description = "Malformed request body", body = String),
        (status = 401, description = "Unauthorized", body = String),
        (status = 500, description = "Internal server error", body = String),
    ),
    tag = "auth"
)]
pub async fn replace_task(
    State(mut state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<Value>,
) -> impl IntoResponse {
    match authenticate(headers).await {
        Ok(_) => {}
        Err(e) => {
            return (StatusCode::UNAUTHORIZED, e).into_response();
        }
    };

    let Some(index) = payload
        .get("index")
        .and_then(|v| v.as_u64())
        .and_then(|v| usize::try_from(v).ok())
    else {
        return (StatusCode::BAD_REQUEST, "Cannot parse index as usize").into_response();
    };

    let is_done = payload.get("isDone").and_then(|v| v.as_bool());
    let name = payload.get("name").and_then(|v| v.as_str());
    let description = payload.get("description").and_then(|v| v.as_str());

    let mut item = match state.get(index) {
        Ok(v) => v,
        Err(e) => {
            return (StatusCode::BAD_REQUEST, e).into_response();
        }
    };

    if let Some(b) = is_done {
        item.is_done = b;
    }

    if let Some(s) = name {
        item.name = s.to_owned();
    }

    if let Some(s) = description {
        item.description = s.to_owned();
    }

    match state.replace(index, item) {
        Ok(_) => (StatusCode::OK, format!("Ok")).into_response(),
        Err(e) => (StatusCode::BAD_REQUEST, format!("Malformed request: {}", e)).into_response(),
    }
}

#[utoipa::path(
    post,
    path = "/register",
    responses(
        (status = 200, description = "Successfully created token", body = Auth),
        (status = 400, description = "Malformed request body", body = String),
        (status = 401, description = "Unauthorized", body = String),
        (status = 500, description = "Internal server error", body = String),
    ),
    tag = "auth"
)]
pub async fn register_user(Json(payload): Json<Value>) -> impl IntoResponse {
    match register(Json(payload)).await {
        Ok(auth) => (StatusCode::OK, Json(auth)).into_response(),
        Err(error) => (StatusCode::BAD_REQUEST, error).into_response(),
    }
}
