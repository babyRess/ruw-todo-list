use super::{
    model::{CreateTodo, TodoResponse, UpdateTodo},
    store::TodoState,
    validation::validate_title,
};
use ruw::prelude::*;

#[derive(Clone)]
pub struct TodoController;

impl ResourceController<TodoState> for TodoController {
    type Id = i64;
    type Resource = TodoResponse;
    type Create = CreateTodo;
    type Update = UpdateTodo;

    fn index(&self, state: TodoState) -> ControllerFuture<'_, Vec<Self::Resource>> {
        Box::pin(async move { state.read(|store| store.list()) })
    }

    fn show(&self, state: TodoState, id: Self::Id) -> ControllerFuture<'_, Option<Self::Resource>> {
        Box::pin(async move { state.read(|store| store.find(id)) })
    }

    fn create(
        &self,
        state: TodoState,
        input: Self::Create,
    ) -> ControllerFuture<'_, Self::Resource> {
        Box::pin(async move { state.write(|store| store.create(input)) })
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
        Box::pin(async move { state.write(|store| store.update(id, input)) })
    }

    fn validate_update(&self, input: &Self::Update) -> ApiResult<()> {
        if let Some(title) = &input.title {
            validate_title(title)?;
        }

        Ok(())
    }

    fn delete(&self, state: TodoState, id: Self::Id) -> ControllerFuture<'_, bool> {
        Box::pin(async move { state.write(|store| store.delete(id)) })
    }

    fn resource_id(&self, resource: &Self::Resource) -> Self::Id {
        resource.id
    }
}
