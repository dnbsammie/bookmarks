<script module lang="ts">
    export { default as layout } from '../../layouts/AppLayout.svelte';
</script>

<script lang="ts">
    import { Form, Link } from '@inertiajs/svelte';
    import type { Bookmark } from '../../types';

    let { bookmark }: { bookmark: Bookmark } = $props();
</script>

<div class="mx-auto flex w-full max-w-xl flex-col gap-8">
    <header>
        <h1 class="text-2xl font-semibold tracking-tight text-zinc-900">Edit bookmark</h1>
        <p class="mt-1 text-sm text-zinc-500">Update the details for “{bookmark.title}”.</p>
    </header>

    <Form action={`/bookmarks/${bookmark.id}`} method="put">
        {#snippet children({ errors, processing })}
            <div class="flex flex-col gap-5">
                <div class="flex flex-col gap-1.5">
                    <label for="title" class="text-sm font-medium text-zinc-700">Title</label>
                    <input
                        id="title"
                        name="title"
                        type="text"
                        required
                        autocomplete="off"
                        value={bookmark.title}
                        class="w-full rounded-lg border border-zinc-300 bg-white px-3 py-2 text-sm text-zinc-900 placeholder:text-zinc-400 focus:border-zinc-500 focus:outline-none focus:ring-2 focus:ring-zinc-500/30"
                    />
                    {#if errors.title}
                        <p class="text-sm text-red-600">{errors.title}</p>
                    {/if}
                </div>

                <div class="flex flex-col gap-1.5">
                    <label for="url" class="text-sm font-medium text-zinc-700">URL</label>
                    <input
                        id="url"
                        name="url"
                        type="url"
                        required
                        autocomplete="url"
                        value={bookmark.url}
                        class="w-full rounded-lg border border-zinc-300 bg-white px-3 py-2 text-sm text-zinc-900 placeholder:text-zinc-400 focus:border-zinc-500 focus:outline-none focus:ring-2 focus:ring-zinc-500/30"
                    />
                    {#if errors.url}
                        <p class="text-sm text-red-600">{errors.url}</p>
                    {/if}
                </div>

                <div class="flex flex-col gap-1.5">
                    <label for="description" class="text-sm font-medium text-zinc-700">Description</label>
                    <textarea
                        id="description"
                        name="description"
                        rows="4"
                        class="w-full rounded-lg border border-zinc-300 bg-white px-3 py-2 text-sm text-zinc-900 placeholder:text-zinc-400 focus:border-zinc-500 focus:outline-none focus:ring-2 focus:ring-zinc-500/30"
                    >{bookmark.description ?? ''}</textarea>
                    {#if errors.description}
                        <p class="text-sm text-red-600">{errors.description}</p>
                    {/if}
                </div>

                <div class="flex items-center gap-3 pt-2">
                    <button
                        type="submit"
                        disabled={processing}
                        class="inline-flex items-center rounded-lg bg-zinc-900 px-4 py-2 text-sm font-medium text-white transition hover:bg-zinc-700 disabled:cursor-not-allowed disabled:opacity-50"
                    >
                        {processing ? 'Saving…' : 'Save changes'}
                    </button>
                    <Link
                        href={`/bookmarks/${bookmark.id}`}
                        class="text-sm font-medium text-zinc-600 transition hover:text-zinc-900"
                    >
                        Cancel
                    </Link>
                </div>
            </div>
        {/snippet}
    </Form>
</div>
