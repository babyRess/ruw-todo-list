use super::validation::{normalize_optional_text, normalize_text, now_timestamp};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum TodoPriority {
    Low,
    #[default]
    Normal,
    High,
}

#[derive(Clone, Debug)]
pub struct TodoItem {
    id: i64,
    title: String,
    description: String,
    completed: bool,
    priority: TodoPriority,
    due_date: Option<String>,
    created_at: u64,
    updated_at: u64,
}

impl TodoItem {
    pub fn id(&self) -> i64 {
        self.id
    }

    pub fn new(id: i64, input: CreateTodo) -> Self {
        let now = now_timestamp();

        Self {
            id,
            title: normalize_text(input.title),
            description: normalize_text(input.description),
            completed: input.completed,
            priority: input.priority,
            due_date: normalize_optional_text(input.due_date),
            created_at: now,
            updated_at: now,
        }
    }

    pub fn apply_update(&mut self, input: UpdateTodo) {
        if let Some(title) = input.title {
            self.title = normalize_text(title);
        }
        if let Some(description) = input.description {
            self.description = normalize_text(description);
        }
        if let Some(completed) = input.completed {
            self.completed = completed;
        }
        if let Some(priority) = input.priority {
            self.priority = priority;
        }
        if let Some(due_date) = input.due_date {
            self.due_date = normalize_optional_text(Some(due_date));
        }

        self.updated_at = now_timestamp();
    }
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

impl From<&TodoItem> for TodoResponse {
    fn from(item: &TodoItem) -> Self {
        Self {
            id: item.id,
            title: item.title.clone(),
            description: item.description.clone(),
            completed: item.completed,
            priority: item.priority,
            due_date: item.due_date.clone(),
            created_at: item.created_at,
            updated_at: item.updated_at,
        }
    }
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
