<?php

use App\Models\Task;
use Inertia\Testing\AssertableInertia as Assert;

test('the task list renders newest first', function () {
    $older = Task::factory()->create();
    $newer = Task::factory()->create();

    $this->get('/tasks')->assertInertia(fn (Assert $page) => $page
        ->component('tasks/index')
        ->where('tasks.0.id', $newer->id)
        ->where('tasks.1.id', $older->id)
    );
});

test('a task can be created', function () {
    $this->post('/tasks', ['title' => 'Try Laravel Rust', 'notes' => 'Compare it with PHP'])
        ->assertRedirect('/tasks');

    $this->assertDatabaseHas('tasks', ['title' => 'Try Laravel Rust', 'completed_at' => null]);
});

test('a task needs a title', function () {
    $this->from('/tasks')
        ->post('/tasks', ['title' => '', 'notes' => 'No title here'])
        ->assertRedirect('/tasks')
        ->assertSessionHasErrors('title');

    $this->assertDatabaseEmpty('tasks');
});

test('a task can be completed and reopened', function () {
    $task = Task::factory()->create();

    $this->post("/tasks/{$task->id}/completion")->assertRedirect('/tasks');
    expect($task->fresh()->isCompleted())->toBeTrue();

    $this->delete("/tasks/{$task->id}/completion")->assertRedirect('/tasks');
    expect($task->fresh()->isCompleted())->toBeFalse();
});

test('a task can be deleted', function () {
    $task = Task::factory()->create();

    $this->delete("/tasks/{$task->id}")->assertRedirect('/tasks');

    $this->assertModelMissing($task);
});

test('the api lists and shows tasks', function () {
    $task = Task::factory()->completed()->create();

    $this->getJson('/api/tasks')
        ->assertOk()
        ->assertJsonFragment(['id' => $task->id, 'title' => $task->title]);

    $this->getJson("/api/tasks/{$task->id}")
        ->assertOk()
        ->assertJsonFragment(['id' => $task->id]);

    $this->getJson('/api/tasks/999999')->assertNotFound();
});
