use ruw::prelude::*;
use serde::{Deserialize, Serialize};
use std::{
    sync::{Arc, Mutex},
    time::{SystemTime, UNIX_EPOCH},
};

#[derive(Clone, Default)]
pub struct TodoState {
    store: Arc<Mutex<TodoStore>>,
}

#[derive(Debug, Default)]
struct TodoStore {
    next_id: i64,
    items: Vec<TodoResponse>,
}

#[derive(Clone)]
pub struct TodoController;

#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum TodoPriority {
    Low,
    #[default]
    Normal,
    High,
}

#[derive(Clone, Debug, Serialize)]
pub struct TodoResponse {
    pub id: i64,
    pub title: String,
    pub description: String,
    pub completed: bool,
    pub priority: TodoPriority,
    pub due_date: Option<String>,
    pub created_at: u64,
    pub updated_at: u64,
}

#[derive(Clone, Debug, Deserialize)]
pub struct CreateTodo {
    pub title: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub completed: bool,
    #[serde(default)]
    pub priority: TodoPriority,
    #[serde(default)]
    pub due_date: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct UpdateTodo {
    pub title: Option<String>,
    pub description: Option<String>,
    pub completed: Option<bool>,
    pub priority: Option<TodoPriority>,
    pub due_date: Option<String>,
}

impl ResourceController<TodoState> for TodoController {
    type Id = i64;
    type Resource = TodoResponse;
    type Create = CreateTodo;
    type Update = UpdateTodo;

    fn index(&self, state: TodoState) -> ControllerFuture<'_, Vec<Self::Resource>> {
        Box::pin(async move {
            let store = state.store.lock().map_err(|_| ApiError::Internal)?;

            Ok(store.items.clone())
        })
    }

    fn show(&self, state: TodoState, id: Self::Id) -> ControllerFuture<'_, Option<Self::Resource>> {
        Box::pin(async move {
            let store = state.store.lock().map_err(|_| ApiError::Internal)?;

            Ok(store.items.iter().find(|item| item.id == id).cloned())
        })
    }

    fn create(
        &self,
        state: TodoState,
        input: Self::Create,
    ) -> ControllerFuture<'_, Self::Resource> {
        Box::pin(async move {
            let mut store = state.store.lock().map_err(|_| ApiError::Internal)?;
            store.next_id += 1;
            let now = now_timestamp();

            let item = TodoResponse {
                id: store.next_id,
                title: input.title.trim().to_owned(),
                description: input.description.trim().to_owned(),
                completed: input.completed,
                priority: input.priority,
                due_date: normalize_optional_text(input.due_date),
                created_at: now,
                updated_at: now,
            };
            store.items.push(item.clone());

            Ok(item)
        })
    }

    fn validate_create(&self, input: &Self::Create) -> ApiResult<()> {
        validate_title(&input.title)
    }

    fn update(
        &self,
        state: TodoState,
        id: Self::Id,
        input: Self::Update,
    ) -> ControllerFuture<'_, Option<Self::Resource>> {
        Box::pin(async move {
            let mut store = state.store.lock().map_err(|_| ApiError::Internal)?;
            let Some(item) = store.items.iter_mut().find(|item| item.id == id) else {
                return Ok(None);
            };

            if let Some(title) = input.title {
                item.title = title.trim().to_owned();
            }
            if let Some(description) = input.description {
                item.description = description.trim().to_owned();
            }
            if let Some(completed) = input.completed {
                item.completed = completed;
            }
            if let Some(priority) = input.priority {
                item.priority = priority;
            }
            if let Some(due_date) = input.due_date {
                item.due_date = normalize_optional_text(Some(due_date));
            }
            item.updated_at = now_timestamp();

            Ok(Some(item.clone()))
        })
    }

    fn validate_update(&self, input: &Self::Update) -> ApiResult<()> {
        if let Some(title) = &input.title {
            validate_title(title)?;
        }

        Ok(())
    }

    fn delete(&self, state: TodoState, id: Self::Id) -> ControllerFuture<'_, bool> {
        Box::pin(async move {
            let mut store = state.store.lock().map_err(|_| ApiError::Internal)?;
            let Some(position) = store.items.iter().position(|item| item.id == id) else {
                return Ok(false);
            };

            store.items.remove(position);
            Ok(true)
        })
    }

    fn resource_id(&self, resource: &Self::Resource) -> Self::Id {
        resource.id
    }
}

fn validate_title(title: &str) -> ApiResult<()> {
    if title.trim().is_empty() {
        Err(ApiError::ValidationFailed)
    } else {
        Ok(())
    }
}

fn normalize_optional_text(value: Option<String>) -> Option<String> {
    value.and_then(|value| {
        let trimmed = value.trim().to_owned();
        if trimmed.is_empty() {
            None
        } else {
            Some(trimmed)
        }
    })
}

fn now_timestamp() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or_default()
}
