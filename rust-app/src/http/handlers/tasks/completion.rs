use laravel::model::update;
use laravel::prelude::*;
use laravel::time::Timestamp;

use crate::http::handlers::tasks;
use crate::models::Task;

pub async fn store(mut task: Task) -> laravel::Result<Redirect> {
    update!(task {
        completed_at: laravel::now()
    })
    .await?;

    Ok(redirect!(tasks::index))
}

pub async fn destroy(mut task: Task) -> laravel::Result<Redirect> {
    update!(task {
        completed_at: None::<Timestamp>
    })
    .await?;

    Ok(redirect!(tasks::index))
}
