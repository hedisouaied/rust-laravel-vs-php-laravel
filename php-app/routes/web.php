<?php

use App\Http\Controllers\TaskCompletionController;
use App\Http\Controllers\TaskController;
use Illuminate\Support\Facades\Route;

Route::inertia('/', 'welcome')->name('home');

Route::resource('tasks', TaskController::class)->only(['index', 'store', 'destroy']);
Route::post('tasks/{task}/completion', [TaskCompletionController::class, 'store'])->name('tasks.completion.store');
Route::delete('tasks/{task}/completion', [TaskCompletionController::class, 'destroy'])->name('tasks.completion.destroy');

Route::middleware(['auth', 'verified'])->group(function () {
    Route::inertia('dashboard', 'dashboard')->name('dashboard');
});

require __DIR__.'/settings.php';
