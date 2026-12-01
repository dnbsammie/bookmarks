<script lang="ts">
    let { error }: { error: { status: number; message: string } } = $props();
</script>

<div class="flex min-h-screen items-center justify-center bg-white px-6 text-zinc-900">
    <main class="flex items-center gap-4 text-zinc-500">
        <span class="border-r border-zinc-200 pr-4 text-lg font-medium text-zinc-900">
            {error.status}
        </span>
        <p class="text-sm">{error.message}</p>
    </main>
</div>
