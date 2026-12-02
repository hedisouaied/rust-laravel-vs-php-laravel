use laravel::prelude::*;

use crate::models::Task;

pub async fn index() -> laravel::Result<Json<Vec<Task>>> {
    let tasks = Task::query().order_by(Task::id.desc()).get().await?;

    Ok(Json(tasks))
}

pub async fn show(task: Task) -> Json<Task> {
    Json(task)
}
