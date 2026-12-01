<script lang="ts">
    import { Link, page } from '@inertiajs/svelte';
    import type { Snippet } from 'svelte';

    let { children }: { children: Snippet } = $props();

    let toast = $derived(page.flash?.toast as string | undefined);
</script>

<div class="min-h-screen bg-neutral-50 text-zinc-900">
    <header class="border-b border-zinc-200 bg-white">
        <div class="mx-auto flex h-16 w-full max-w-4xl items-center justify-between gap-6 px-6">
            <Link
                href="/bookmarks"
                class="text-lg font-semibold tracking-tight text-zinc-900 transition hover:text-zinc-600"
            >
                bookmarks
            </Link>

            <nav class="flex items-center gap-4 text-sm font-medium">
                <Link href="/bookmarks" class="text-zinc-600 transition hover:text-zinc-900">Bookmarks</Link>
            </nav>
        </div>
    </header>

    {#if toast}
        <div class="mx-auto w-full max-w-4xl px-6 pt-4">
            <p
                role="status"
                class="rounded-lg border border-emerald-200 bg-emerald-50 px-4 py-3 text-sm text-emerald-800"
            >
                {toast}
            </p>
        </div>
    {/if}

    <main class="mx-auto w-full max-w-4xl px-6 py-10">
        {@render children()}
    </main>
</div>
