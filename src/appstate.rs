use std::sync::{Arc, RwLock};

use chrono::{DateTime, Utc};
use serde::Serialize;
use serde_json::Value;

#[derive(Serialize, Clone)]
pub struct TodoItem {
    is_done: bool,
    name: String,
    description: String,
    date_added: DateTime<Utc>,
}

impl TodoItem {
    pub(crate) fn try_new(
        done: Option<&serde_json::Value>,
        name: Option<&serde_json::Value>,
        desc: Option<&serde_json::Value>,
    ) -> Result<Self, String> {
        let done = match done {
            Some(Value::Bool(b)) => *b,
            _ => false,
        };

        let name = match name {
            Some(Value::String(s)) => s.clone(),
            _ => return Err(format!("Cannot parse field `name`")),
        };

        let description = match desc {
            Some(Value::String(s)) => s.clone(),
            _ => return Err(format!("Cannot parse field `description`")),
        };

        Ok(Self {
            is_done: done,
            name,
            description,
            date_added: chrono::Utc::now(),
        })
    }
}

#[derive(Clone)]
pub struct AppState {
    pub(crate) todo_list: Arc<RwLock<Vec<TodoItem>>>,
}

impl AppState {
    pub fn add(&mut self, item: TodoItem) -> Result<(), String> {
        let write = self.todo_list.write();

        match write {
            Ok(mut a) => {
                a.push(item);
                Ok(())
            }
            Err(_) => Err(format!("Failed to lock file")),
        }
    }

    pub fn remove(&mut self, index: usize) -> Result<(), String> {
        let write = self.todo_list.write();

        match write {
            Ok(mut a) => {
                if index < a.len() {
                    a.remove(index);
                    Ok(())
                } else {
                    Err(format!("Index out of range"))
                }
            }
            Err(_) => Err(format!("Failed to lock file")),
        }
    }

    pub fn replace(&mut self, index: usize, new: TodoItem) -> Result<(), String> {
        let write = self.todo_list.write();

        match write {
            Ok(mut a) => {
                if index < a.len() {
                    a[index] = new;
                    Ok(())
                } else {
                    Err(format!("Index out of range"))
                }
            }
            Err(_) => Err(format!("Failed to lock file")),
        }
    }

    pub fn new() -> Self {
        Self {
            todo_list: Arc::new(RwLock::new(vec![])),
        }
    }
}
