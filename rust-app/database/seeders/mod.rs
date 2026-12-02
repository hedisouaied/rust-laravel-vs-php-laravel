use laravel::db::seeder;
use laravel::model::create;

use crate::models::{Task, User};

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    create!(User::factory() {
        name: "Test User",
        email: "test@example.com",
    })
    .await?;

    Task::factory().count(150).create().await?;
    Task::factory().completed().count(50).create().await?;

    Ok(())
}
