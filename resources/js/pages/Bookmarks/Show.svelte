<script module lang="ts">
    export { default as layout } from '../../layouts/AppLayout.svelte';
</script>

<script lang="ts">
    import { Link, router } from '@inertiajs/svelte';
    import type { Bookmark } from '../../types';

    let { bookmark }: { bookmark: Bookmark } = $props();

    function destroy(bookmark: Bookmark) {
        if (confirm(`Delete “${bookmark.title}”?`)) {
            router.delete(`/bookmarks/${bookmark.id}`);
        }
    }

    function formatDate(value: string) {
        return new Date(value).toLocaleString('en-US', {
            year: 'numeric',
            month: 'short',
            day: 'numeric',
            hour: 'numeric',
            minute: '2-digit',
            timeZone: 'UTC',
        });
    }
</script>

<div class="flex flex-col gap-8">
    <header class="flex flex-wrap items-start justify-between gap-4">
        <div class="min-w-0">
            <h1 class="text-2xl font-semibold tracking-tight text-zinc-900">{bookmark.title}</h1>
            <a
                href={bookmark.url}
                target="_blank"
                rel="noopener noreferrer"
                class="mt-1 block truncate text-sm text-blue-600 underline-offset-4 hover:underline"
            >
                {bookmark.url}
            </a>
        </div>

        <div class="flex shrink-0 items-center gap-3 text-sm font-medium">
            <Link
                href={`/bookmarks/${bookmark.id}/edit`}
                class="inline-flex items-center rounded-lg bg-zinc-900 px-4 py-2 text-white transition hover:bg-zinc-700"
            >
                Edit
            </Link>
            <button
                type="button"
                onclick={() => destroy(bookmark)}
                class="inline-flex items-center rounded-lg border border-red-200 px-4 py-2 text-red-600 transition hover:bg-red-50"
            >
                Delete
            </button>
        </div>
    </header>

    <div class="rounded-xl border border-zinc-200 bg-white p-6 shadow-sm">
        <dl class="flex flex-col gap-6">
            <div>
                <dt class="text-xs font-medium uppercase tracking-wide text-zinc-400">Description</dt>
                <dd class="mt-2 whitespace-pre-line text-sm leading-relaxed text-zinc-700">
                    {bookmark.description ?? 'No description provided.'}
                </dd>
            </div>

            <div class="grid gap-6 border-t border-zinc-100 pt-6 sm:grid-cols-2">
                <div>
                    <dt class="text-xs font-medium uppercase tracking-wide text-zinc-400">Created</dt>
                    <dd class="mt-1 text-sm text-zinc-700">{formatDate(bookmark.created_at)}</dd>
                </div>
                <div>
                    <dt class="text-xs font-medium uppercase tracking-wide text-zinc-400">Updated</dt>
                    <dd class="mt-1 text-sm text-zinc-700">{formatDate(bookmark.updated_at)}</dd>
                </div>
            </div>
        </dl>
    </div>

    <div>
        <Link href="/bookmarks" class="text-sm font-medium text-zinc-600 transition hover:text-zinc-900">
            ← Back to bookmarks
        </Link>
    </div>
</div>
