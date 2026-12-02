# Laravel Rust vs Laravel PHP: the same app, twice

Laravel Rust launched its first public beta on December 1, 2026. To learn what actually changed, this repo builds the **same small Tasks app** in both frameworks and compares the code, the tests, and the performance.

| | `rust-app/` | `php-app/` |
| --- | --- | --- |
| Framework | Laravel Rust `laravel-rust` 0.1.4 (beta) on Rust 1.100 | Laravel 13.45 on PHP 8.5 |
| Frontend | Inertia v3 + React + TypeScript + Tailwind v4 | Inertia + React + TypeScript + Tailwind (React starter kit) |
| Database | MySQL 8 (`rust_app`) | MySQL 8 (`php_app`) |
| Tests | `cargo test` (8 tests) | Pest (48 tests, 6 for tasks) |

Both apps have the same features:

- `GET /tasks`: an Inertia page that lists tasks, newest first
- `POST /tasks`: create a task (title required, ≤255 chars; notes optional, ≤2000 chars)
- `DELETE /tasks/{task}`: delete a task
- `POST` / `DELETE /tasks/{task}/completion`: complete or reopen a task
- `GET /api/tasks` and `GET /api/tasks/{task}`: JSON API

## Running it

```sh
# Rust
cd rust-app
laravel migrate:fresh --seed
laravel dev                      # http://127.0.0.1:8000/tasks

# PHP
cd php-app
php artisan migrate:fresh --seed
composer run dev                 # http://127.0.0.1:8000/tasks

# Tests
cd rust-app && cargo test
cd php-app && ./vendor/bin/pest
```

## Side by side

### Migration

```rust
// rust-app/database/migrations/2026_12_02_133932_create_tasks_table.rs
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("tasks", |table| {
            table.id();
            table.string("title");
            table.text("notes").nullable();
            table.timestamp("completed_at").nullable();
            table.timestamps();
        })
        .await
}
```

```php
// php-app/database/migrations/2026_12_02_133823_create_tasks_table.php
public function up(): void
{
    Schema::create('tasks', function (Blueprint $table) {
        $table->id();
        $table->string('title');
        $table->text('notes')->nullable();
        $table->timestamp('completed_at')->nullable();
        $table->timestamps();
    });
}
```

These are almost identical. The difference: Rust migrations are **forward-only** (no `down()`), and they are **compiled into the binary**.

### Model

```rust
// rust-app/src/models/task.rs
#[model]
pub struct Task {
    pub id: i64,
    pub title: String,
    pub notes: Option<String>,
    pub completed_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
```

```php
// php-app/app/Models/Task.php
#[Fillable(['title', 'notes', 'completed_at'])]
class Task extends Model
{
    protected function casts(): array
    {
        return ['completed_at' => 'datetime'];
    }
}
```

In PHP, columns are discovered at runtime and you list what may be mass-assigned. In Rust, the struct *is* the schema: every column is typed, nullable columns are `Option<T>`, and `Task::title` is a typed column that the compiler checks.

### Validation

```rust
// rust-app/src/http/handlers/tasks.rs
#[laravel::input(fills = Task)]
#[validate(anyone)]
pub struct NewTask {
    #[validate(required, max_length(255))]
    pub title: String,
    #[validate(max_length(2000))]
    pub notes: Option<String>,
}
```

```php
// php-app/app/Http/Requests/StoreTaskRequest.php
public function authorize(): bool { return true; }

public function rules(): array
{
    return [
        'title' => ['required', 'string', 'max:255'],
        'notes' => ['nullable', 'string', 'max:2000'],
    ];
}
```

In Rust, `#[validate(anyone)]` is **mandatory**: an input struct that doesn't say who may submit it fails to compile. `fills = Task` means only the declared fields can ever be mass-assigned. No `string` rule is needed because the Rust type already guarantees it.

### Handlers vs controllers

```rust
// rust-app/src/http/handlers/tasks.rs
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
```

```php
// php-app/app/Http/Controllers/TaskController.php
public function index(): Response
{
    return Inertia::render('tasks/index', [
        'tasks' => Task::orderByDesc('id')->get(),
    ]);
}

public function store(StoreTaskRequest $request): RedirectResponse
{
    Task::create($request->validated());

    return to_route('tasks.index');
}

public function destroy(Task $task): RedirectResponse
{
    $task->delete();

    return to_route('tasks.index');
}
```

The two have the same shape. Rust handlers are plain `async fn`s (no controller class). Route-model binding works the same way (`task: Task`). `redirect!(index)` links to a **handler, not a route name**, so renaming a handler breaks the build instead of breaking a link at runtime. `task.delete()` consumes the model, so the compiler won't let you use it after deleting it.

### Routes

```rust
// rust-app/src/routes/web.rs
resource!(tasks::{index, store, destroy});
resource!(tasks::completion).single();
```

```php
// php-app/routes/web.php
Route::resource('tasks', TaskController::class)->only(['index', 'store', 'destroy']);
Route::post('tasks/{task}/completion', [TaskCompletionController::class, 'store']);
Route::delete('tasks/{task}/completion', [TaskCompletionController::class, 'destroy']);
```

In Rust, a nested module (`tasks::completion`) becomes a nested URI (`/tasks/{task}/completion`) automatically.

### Tests

```rust
// rust-app/tests/tasks.rs
#[laravel::test]
async fn a_task_needs_a_title(app: Application) {
    app.post("/tasks")
        .from("/tasks")
        .form([("title", ""), ("notes", "No title here")])
        .await
        .assert_redirect_back_with_errors(&["title"]);

    app.assert_database_empty("tasks").await;
}
```

```php
// php-app/tests/Feature/TaskTest.php
test('a task needs a title', function () {
    $this->from('/tasks')
        ->post('/tasks', ['title' => '', 'notes' => 'No title here'])
        ->assertRedirect('/tasks')
        ->assertSessionHasErrors('title');

    $this->assertDatabaseEmpty('tasks');
});
```

If you know Laravel testing, you already know Laravel Rust testing. Each Rust test gets its own database copy, so the tests run **in parallel** by default.

## Benchmark

See [`bench/run.sh`](bench/run.sh) and [`bench/RESULTS.md`](bench/RESULTS.md).
