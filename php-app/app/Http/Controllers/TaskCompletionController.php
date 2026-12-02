<?php

namespace App\Http\Controllers;

use App\Models\Task;
use Illuminate\Http\RedirectResponse;

class TaskCompletionController extends Controller
{
    public function store(Task $task): RedirectResponse
    {
        $task->update(['completed_at' => now()]);

        return to_route('tasks.index');
    }

    public function destroy(Task $task): RedirectResponse
    {
        $task->update(['completed_at' => null]);

        return to_route('tasks.index');
    }
}
