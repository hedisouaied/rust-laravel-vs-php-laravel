<?php

use App\Models\Task;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Route;

Route::get('/user', function (Request $request) {
    return $request->user();
})->middleware('auth:sanctum');

Route::get('/tasks', fn () => Task::orderByDesc('id')->get());
Route::get('/tasks/{task}', fn (Task $task) => $task);
