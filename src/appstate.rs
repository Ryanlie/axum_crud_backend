use std::sync::{Arc, RwLock};

use crate::TodoItem;

#[derive(Clone)]
pub struct AppState {
    pub todo_list: Arc<RwLock<Vec<TodoItem>>>,
}

impl AppState {
    pub fn add_item(&mut self, item: TodoItem) -> Result<(), String> {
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
            // authorized: Arc::new(RwLock::new(vec![]))
        }
    }

    pub fn get(&self, index: usize) -> Result<TodoItem, String> {
        let read = self
            .todo_list
            .read()
            .map_err(|_| "Cannot obtain lock".to_string())?;
        read.get(index)
            .cloned()
            .ok_or("Index out of range".to_string())
    }
}
