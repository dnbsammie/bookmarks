<script module lang="ts">
    export { default as layout } from '../../layouts/AppLayout.svelte';
</script>

<script lang="ts">
    import { Link, router } from '@inertiajs/svelte';
    import type { Bookmark } from '../../types';

    let { bookmarks }: { bookmarks: Bookmark[] } = $props();

    function destroy(bookmark: Bookmark) {
        if (confirm(`Delete “${bookmark.title}”?`)) {
            router.delete(`/bookmarks/${bookmark.id}`);
        }
    }

    function formatDate(value: string) {
        return new Date(value).toLocaleDateString('en-US', {
            year: 'numeric',
            month: 'short',
            day: 'numeric',
            timeZone: 'UTC',
        });
    }
</script>

<div class="flex flex-col gap-8">
    <header class="flex flex-wrap items-end justify-between gap-4">
        <div>
            <h1 class="text-2xl font-semibold tracking-tight text-zinc-900">Bookmarks</h1>
            <p class="mt-1 text-sm text-zinc-500">
                {bookmarks.length === 0 ? 'Nothing saved yet.' : `${bookmarks.length} saved`}
            </p>
        </div>

        <Link
            href="/bookmarks/create"
            class="inline-flex items-center rounded-lg bg-zinc-900 px-4 py-2 text-sm font-medium text-white transition hover:bg-zinc-700 focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-zinc-900"
        >
            New bookmark
        </Link>
    </header>

    {#if bookmarks.length === 0}
        <div class="rounded-xl border border-dashed border-zinc-300 bg-white px-6 py-16 text-center">
            <h2 class="text-base font-medium text-zinc-900">No bookmarks yet</h2>
            <p class="mt-1 text-sm text-zinc-500">Save your first link to see it here.</p>
            <div class="mt-6">
                <Link
                    href="/bookmarks/create"
                    class="inline-flex items-center rounded-lg bg-zinc-900 px-4 py-2 text-sm font-medium text-white transition hover:bg-zinc-700"
                >
                    Add a bookmark
                </Link>
            </div>
        </div>
    {:else}
        <ul class="flex flex-col gap-4">
            {#each bookmarks as bookmark (bookmark.id)}
                <li class="rounded-xl border border-zinc-200 bg-white p-5 shadow-sm">
                    <div class="flex flex-wrap items-start justify-between gap-4">
                        <div class="min-w-0">
                            <h2 class="truncate text-base font-semibold text-zinc-900">
                                <Link href={`/bookmarks/${bookmark.id}`} class="hover:text-zinc-600">
                                    {bookmark.title}
                                </Link>
                            </h2>

                            <a
                                href={bookmark.url}
                                target="_blank"
                                rel="noopener noreferrer"
                                class="mt-1 block truncate text-sm text-blue-600 underline-offset-4 hover:underline"
                            >
                                {bookmark.url}
                            </a>

                            {#if bookmark.description}
                                <p class="mt-3 line-clamp-2 text-sm leading-relaxed text-zinc-600">
                                    {bookmark.description}
                                </p>
                            {/if}

                            <p class="mt-3 text-xs text-zinc-400">Added {formatDate(bookmark.created_at)}</p>
                        </div>

                        <div class="flex shrink-0 items-center gap-3 text-sm font-medium">
                            <Link
                                href={`/bookmarks/${bookmark.id}`}
                                class="text-zinc-600 transition hover:text-zinc-900"
                            >
                                View
                            </Link>
                            <Link
                                href={`/bookmarks/${bookmark.id}/edit`}
                                class="text-zinc-600 transition hover:text-zinc-900"
                            >
                                Edit
                            </Link>
                            <button
                                type="button"
                                onclick={() => destroy(bookmark)}
                                class="text-red-600 transition hover:text-red-800"
                            >
                                Delete
                            </button>
                        </div>
                    </div>
                </li>
            {/each}
        </ul>
    {/if}
</div>
