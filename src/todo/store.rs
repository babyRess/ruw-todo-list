use super::model::{CreateTodo, TodoItem, TodoResponse, UpdateTodo};
use ruw::prelude::*;
use std::sync::{Arc, Mutex};

#[derive(Clone, Default)]
pub struct TodoState {
    store: Arc<Mutex<TodoStore>>,
}

impl TodoState {
    pub(super) fn read<T>(&self, action: impl FnOnce(&TodoStore) -> T) -> ApiResult<T> {
        let store = self.store.lock().map_err(|_| ApiError::Internal)?;

        Ok(action(&store))
    }

    pub(super) fn write<T>(&self, action: impl FnOnce(&mut TodoStore) -> T) -> ApiResult<T> {
        let mut store = self.store.lock().map_err(|_| ApiError::Internal)?;

        Ok(action(&mut store))
    }
}

#[derive(Debug, Default)]
pub(super) struct TodoStore {
    next_id: i64,
    items: Vec<TodoItem>,
}

impl TodoStore {
    pub fn list(&self) -> Vec<TodoResponse> {
        self.items.iter().map(TodoResponse::from).collect()
    }

    pub fn find(&self, id: i64) -> Option<TodoResponse> {
        self.find_item(id).map(TodoResponse::from)
    }

    pub fn create(&mut self, input: CreateTodo) -> TodoResponse {
        let id = self.allocate_id();
        let item = TodoItem::new(id, input);
        let response = TodoResponse::from(&item);

        self.items.push(item);
        response
    }

    pub fn update(&mut self, id: i64, input: UpdateTodo) -> Option<TodoResponse> {
        let item = self.find_item_mut(id)?;

        item.apply_update(input);
        Some(TodoResponse::from(&*item))
    }

    pub fn delete(&mut self, id: i64) -> bool {
        let Some(position) = self.items.iter().position(|item| item.id() == id) else {
            return false;
        };

        self.items.remove(position);
        true
    }

    fn allocate_id(&mut self) -> i64 {
        self.next_id += 1;
        self.next_id
    }

    fn find_item(&self, id: i64) -> Option<&TodoItem> {
        self.items.iter().find(|item| item.id() == id)
    }

    fn find_item_mut(&mut self, id: i64) -> Option<&mut TodoItem> {
        self.items.iter_mut().find(|item| item.id() == id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::todo::model::TodoPriority;

    #[test]
    fn create_trims_text_and_assigns_ids() {
        let mut store = TodoStore::default();

        let first = store.create(CreateTodo {
            title: "  Read Rust  ".to_owned(),
            description: "  Refactor controller  ".to_owned(),
            completed: false,
            priority: TodoPriority::High,
            due_date: Some(" 2026-06-04 ".to_owned()),
        });
        let second = store.create(CreateTodo {
            title: "Ship".to_owned(),
            description: String::new(),
            completed: false,
            priority: TodoPriority::Normal,
            due_date: None,
        });

        assert_eq!(first.id, 1);
        assert_eq!(first.title, "Read Rust");
        assert_eq!(first.description, "Refactor controller");
        assert_eq!(first.priority, TodoPriority::High);
        assert_eq!(first.due_date.as_deref(), Some("2026-06-04"));
        assert_eq!(second.id, 2);
    }

    #[test]
    fn update_can_clear_due_date_with_blank_text() {
        let mut store = TodoStore::default();
        let todo = store.create(CreateTodo {
            title: "Plan".to_owned(),
            description: String::new(),
            completed: false,
            priority: TodoPriority::Normal,
            due_date: Some("2026-06-04".to_owned()),
        });

        let updated = store
            .update(
                todo.id,
                UpdateTodo {
                    title: None,
                    description: None,
                    completed: Some(true),
                    priority: None,
                    due_date: Some(" ".to_owned()),
                },
            )
            .expect("todo should update");

        assert!(updated.completed);
        assert_eq!(updated.due_date, None);
    }
}
