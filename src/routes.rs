use crate::appstate::*;
use axum::{Json, extract::State, http::StatusCode, response::IntoResponse};
use serde_json::Value;

pub async fn fallback_handler() -> impl IntoResponse {
    StatusCode::NOT_FOUND
}

pub async fn home_page() -> impl IntoResponse {
    "Welcome"
}

pub async fn get_task(State(state): State<AppState>) -> impl IntoResponse {
    match state.todo_list.read() {
        Ok(list) => Json(list.clone()).into_response(),
        Err(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Failed to read list"),
        )
            .into_response(),
    }
}

pub async fn add_task(
    State(mut state): State<AppState>,
    Json(payload): Json<Value>,
) -> impl IntoResponse {
    let is_done = payload.get("isDone");
    let name = payload.get("name");
    let description = payload.get("description");

    let todo = match TodoItem::try_new(is_done, name, description) {
        Ok(i) => i,
        Err(e) => {
            return (StatusCode::BAD_REQUEST, format!("Malformed request: {}", e)).into_response();
        }
    };

    match state.add(todo) {
        Ok(_) => (StatusCode::OK, format!("Ok")).into_response(),
        Err(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Error while adding todo item"),
        )
            .into_response(),
    }
}

pub async fn remove_task(
    State(mut state): State<AppState>,
    Json(payload): Json<Value>,
) -> impl IntoResponse {
    let item_index = payload.get("index");

    let number = match item_index {
        Some(Value::Number(i)) => i,
        _ => {
            return (
                StatusCode::BAD_REQUEST,
                format!("Malformed request: `index` field not specified"),
            )
                .into_response();
        }
    };

    let index = match number.as_u64() {
        Some(i) => match i.try_into() {
            Ok(i) => i,
            Err(_) => {
                return (
                    StatusCode::BAD_REQUEST,
                    format!("Malformed request: Index out of range"),
                )
                    .into_response();
            }
        },
        None => {
            return (
                StatusCode::BAD_REQUEST,
                format!("Malformed request: Cannot parse `index` as positive a integer"),
            )
                .into_response();
        }
    };

    match state.remove(index) {
        Ok(_) => (StatusCode::OK, format!("Ok")).into_response(),
        Err(e) => (StatusCode::BAD_REQUEST, format!("Malformed request: {}", e)).into_response(),
    }
}

pub async fn replace_task(
    State(mut state): State<AppState>,
    Json(payload): Json<Value>,
) -> impl IntoResponse {
    let item_index = payload.get("index");

    let number = match item_index {
        Some(Value::Number(i)) => i,
        _ => {
            return (
                StatusCode::BAD_REQUEST,
                format!("Malformed request: `index` field not specified"),
            )
                .into_response();
        }
    };

    let index = match number.as_u64() {
        Some(i) => match i.try_into() {
            Ok(i) => i,
            Err(_) => {
                return (
                    StatusCode::BAD_REQUEST,
                    format!("Malformed request: Index out of range"),
                )
                    .into_response();
            }
        },
        None => {
            return (
                StatusCode::BAD_REQUEST,
                format!("Malformed request: Cannot parse `index` as positive a integer"),
            )
                .into_response();
        }
    };

    let is_done = payload.get("isDone");
    let name = payload.get("name");
    let description = payload.get("description");

    let new = match TodoItem::try_new(is_done, name, description) {
        Ok(i) => i,
        Err(e) => {
            return (StatusCode::BAD_REQUEST, format!("Malformed request: {}", e)).into_response();
        }
    };

    match state.replace(index, new) {
        Ok(_) => (StatusCode::OK, format!("Ok")).into_response(),
        Err(e) => (StatusCode::BAD_REQUEST, format!("Malformed request: {}", e)).into_response(),
    }
}
