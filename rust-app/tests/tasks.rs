use app::models::Task;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_task_list_renders_newest_first(app: Application) -> laravel::Result<()> {
    let older = Task::factory().create().await?;
    let newer = Task::factory().create().await?;

    app.get("/tasks")
        .await
        .assert_inertia()
        .component("Tasks/Index")
        .equals("tasks.0.id", newer.id)
        .equals("tasks.1.id", older.id);

    Ok(())
}

#[laravel::test]
async fn a_task_can_be_created(app: Application) {
    app.post("/tasks")
        .form([("title", "Try Laravel Rust"), ("notes", "Compare it with PHP")])
        .await
        .assert_redirect_to("/tasks");

    app.assert_database_has("tasks", json!({ "title": "Try Laravel Rust", "completed_at": null }))
        .await;
}

#[laravel::test]
async fn a_task_needs_a_title(app: Application) {
    app.post("/tasks")
        .from("/tasks")
        .form([("title", ""), ("notes", "No title here")])
        .await
        .assert_redirect_back_with_errors(&["title"]);

    app.assert_database_empty("tasks").await;
}

#[laravel::test]
async fn a_task_can_be_completed_and_reopened(app: Application) -> laravel::Result<()> {
    let task = Task::factory().create().await?;

    app.post(format!("/tasks/{}/completion", task.id))
        .await
        .assert_redirect_to("/tasks");
    assert!(Task::find_or_fail(task.id).await?.is_completed());

    app.delete(format!("/tasks/{}/completion", task.id))
        .await
        .assert_redirect_to("/tasks");
    assert!(!Task::find_or_fail(task.id).await?.is_completed());

    Ok(())
}

#[laravel::test]
async fn a_task_can_be_deleted(app: Application) -> laravel::Result<()> {
    let task = Task::factory().create().await?;

    app.delete(format!("/tasks/{}", task.id))
        .await
        .assert_redirect_to("/tasks");

    app.assert_model_missing(&task).await;

    Ok(())
}

#[laravel::test]
async fn the_api_lists_and_shows_tasks(app: Application) -> laravel::Result<()> {
    let task = Task::factory().completed().create().await?;

    app.get("/api/tasks")
        .await
        .assert_ok()
        .assert_json_fragment(json!({ "id": task.id, "title": task.title }));

    app.get(format!("/api/tasks/{}", task.id))
        .await
        .assert_ok()
        .assert_json_fragment(json!({ "id": task.id }));

    app.get("/api/tasks/999999").await.assert_not_found();

    Ok(())
}
