import { Form, router } from '@inertiajs/react';

interface Task {
    id: number;
    title: string;
    notes: string | null;
    completed_at: string | null;
    created_at: string;
}

interface Props {
    tasks: Task[];
}

export default function Index({ tasks }: Props) {
    const remaining = tasks.filter((task) => task.completed_at === null).length;

    return (
        <main className="min-h-screen bg-zinc-50 px-6 py-16 font-sans text-zinc-800">
            <div className="mx-auto flex max-w-xl flex-col gap-8">
                <header className="flex items-end justify-between">
                    <div>
                        <p className="text-xs font-semibold tracking-widest text-[#F53003] uppercase">Laravel Rust</p>
                        <h1 className="font-serif text-5xl">Tasks</h1>
                    </div>
                    <p className="text-sm text-zinc-500">
                        {remaining} of {tasks.length} left
                    </p>
                </header>

                <Form
                    action="/tasks"
                    method="post"
                    resetOnSuccess
                    className="flex flex-col gap-3 rounded-xl border border-zinc-200 bg-white p-4 shadow-sm"
                >
                    {({ errors, processing }) => (
                        <>
                            <input
                                name="title"
                                placeholder="What needs doing?"
                                className="rounded-lg border border-zinc-200 px-3 py-2 outline-none focus:border-[#F53003]"
                            />
                            {errors.title && <p className="text-sm text-red-600">{errors.title}</p>}
                            <textarea
                                name="notes"
                                placeholder="Notes (optional)"
                                rows={2}
                                className="rounded-lg border border-zinc-200 px-3 py-2 outline-none focus:border-[#F53003]"
                            />
                            {errors.notes && <p className="text-sm text-red-600">{errors.notes}</p>}
                            <button
                                type="submit"
                                disabled={processing}
                                className="self-end rounded-lg bg-[#F53003] px-4 py-2 text-sm font-medium text-white disabled:opacity-50"
                            >
                                Add task
                            </button>
                        </>
                    )}
                </Form>

                <ul className="flex flex-col gap-2">
                    {tasks.map((task) => (
                        <TaskRow key={task.id} task={task} />
                    ))}
                    {tasks.length === 0 && <li className="text-center text-sm text-zinc-400">Nothing to do yet.</li>}
                </ul>
            </div>
        </main>
    );
}

function TaskRow({ task }: { task: Task }) {
    const completed = task.completed_at !== null;

    const toggle = () =>
        completed
            ? router.delete(`/tasks/${task.id}/completion`, { preserveScroll: true })
            : router.post(`/tasks/${task.id}/completion`, {}, { preserveScroll: true });

    return (
        <li className="flex items-start gap-3 rounded-xl border border-zinc-200 bg-white p-4">
            <input type="checkbox" checked={completed} onChange={toggle} className="mt-1 size-4 accent-[#F53003]" />
            <div className="flex-1">
                <p className={completed ? 'text-zinc-400 line-through' : 'font-medium'}>{task.title}</p>
                {task.notes && <p className="mt-1 text-sm text-zinc-500">{task.notes}</p>}
            </div>
            <button
                type="button"
                onClick={() => router.delete(`/tasks/${task.id}`, { preserveScroll: true })}
                className="text-sm text-zinc-400 hover:text-red-600"
            >
                Delete
            </button>
        </li>
    );
}
