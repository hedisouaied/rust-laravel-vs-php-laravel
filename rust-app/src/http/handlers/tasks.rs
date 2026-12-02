use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;

use crate::models::Task;

pub mod completion;

#[laravel::input(fills = Task)]
#[validate(anyone)]
pub struct NewTask {
    #[validate(required, max_length(255))]
    pub title: String,
    #[validate(max_length(2000))]
    pub notes: Option<String>,
}

pub async fn index() -> laravel::Result<Page> {
    let tasks = Task::query().order_by(Task::id.desc()).get().await?;

    Ok(inertia::render("Tasks/Index", props! { tasks }))
}

pub async fn store(Valid(input): Valid<NewTask>) -> laravel::Result<Redirect> {
    create!(Task { ..input }).await?;

    Ok(redirect!(index))
}

pub async fn destroy(task: Task) -> laravel::Result<Redirect> {
    task.delete().await?;

    Ok(redirect!(index))
}
