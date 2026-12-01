---
name: inertia-frontend
description: Builds Inertia v3, Svelte 5, TypeScript, and Tailwind frontend pages and forms in a Laravel for Rust application. Use when creating or editing files under resources/js/, resources/css/, resources/views/, or wiring Inertia responses and shared props.
---

# Inertia Frontend (Svelte 5 + TypeScript + Vite Plus)

Consult `<docs>/inertia.md` (via `.agents/skills/writing-laravel-rust-apps/scripts/docs-path.sh`) for Laravel for Rust's server-side Inertia integration (rendering, deferred/live props, flash data, error pages, SSR, and testing). For client-side Inertia v3 APIs (`@inertiajs/svelte`, `<Form>`, `useForm`, persistent layouts, manual visits, scroll management), consult the official Inertia docs at https://inertiajs.com/docs/v3—just note that server-side examples there are written in Laravel PHP, so always check the installed `<docs>/inertia.md` for the Rust API.

## Layout

- `resources/js/app.ts` — Inertia Svelte client entry point.
- `resources/js/pages/` — Svelte page components matching `inertia::render("Posts/Index", ...)` → `resources/js/pages/Posts/Index.svelte`.
- `resources/js/pages/Error.svelte` — Custom Inertia error page.
- `resources/js/layouts/` — Persistent page layouts.
- `resources/js/types.ts` — Shared frontend types.
- `resources/views/app.html` — Root HTML template.
- `resources/css/app.css` — Tailwind CSS v4 entry point.
- `src/http/middleware/handle_inertia_requests.rs` — Shared props, root view, error page, and asset versioning.

Put reusable components in `resources/js/components/`, layouts in `resources/js/layouts/`, and shared types in `resources/js/types.ts`. Keep types used by only one page in the page file.

## Backend-to-Frontend Conventions

- Render pages from `web` routes using `inertia::render("Resource/Page", props! { ... })`. Inertia routes must run `HandleInertiaRequests` (registered on the `web` middleware group in `src/app.rs`).
- Pass only the props the page needs—avoid dumping sensitive columns (like password hashes or tokens) into serialized props.
- Use `HandleInertiaRequests::share` for shared props, such as an authenticated user summary or the app name.
- For a one-time message after a form submission, call `inertia::flash` before returning the redirect. Read the message from `page.flash` and check its type before rendering it, for example with `typeof toast === 'string'`.
- The starter's `props.status` comes from session flash, such as a notice set with `Redirect::with` before Inertia middleware runs. See `inertia.md#expired-pages` in the installed docs for that pattern.
- Return `redirect!(...)` or `Redirect::to(...)` after `POST`/`PUT`/`PATCH`/`DELETE` handlers so Inertia follows the redirect cleanly. Validation errors automatically redirect back with errors attached to the form.

## Svelte 5, Inertia v3 & Tailwind v4 Conventions

- Type every page component's props explicitly with Svelte 5 runes: `let { bookmarks }: { bookmarks: Bookmark[] } = $props();`.
- Use `$derived` for computed values and `$effect`/`onMount` for browser-only work. Never touch `window` or `document` during SSR.
- Always use Inertia's `<Link>` component (not `<a>` tags) for internal links so navigation stays client-side.
- Prefer Inertia's `<Form>` component from `@inertiajs/svelte` for form submissions. It handles validation errors, `processing`, and resets cleanly. Read its slot state with a snippet:
  ```svelte
  <Form action="/bookmarks" method="post">
      {#snippet children({ errors, processing })}
          <input name="title" value={...} />
          {#if errors.title}<p>{errors.title}</p>{/if}
          <button type="submit" disabled={processing}>Save</button>
      {/snippet}
  </Form>
  ```
  Use `useForm` only when you need programmatic control, and never submit raw `<form>` elements without Inertia.
- Use persistent layouts per page instead of wrapping content manually:
  ```svelte
  <script module lang="ts">
      export { default as layout } from '../../layouts/AppLayout.svelte';
  </script>
  ```
- Always handle the initial `undefined` state with a loading or skeleton state when rendering deferred props.
- Configure Tailwind CSS v4 theme tokens in `resources/css/app.css` with `@import "tailwindcss";` and `@theme` (do not create a `tailwind.config.js`). Avoid deprecated v3 utilities (`bg-opacity-*` → `bg-blue-500/50`, `flex-shrink-*` → `shrink-*`, `flex-grow-*` → `grow-*`), prefer `gap-*` over margins for spacing between siblings, and match existing `dark:` variants if the app supports dark mode.
- If SSR is enabled, keep initial server and client renders identical—pass timestamps, locale, or random values from Rust props, or initialize browser-only state inside `$effect`/`onMount`.
- If frontend changes aren't appearing or you hit a Vite manifest error, run `npm run build` (or ensure `npm run dev` is running).

## Verification Commands

```sh
npm run types:check   # svelte-check + TypeScript
npm run check         # Vite Plus lint/format check
npm run build         # Production frontend build
npm run build:ssr     # Production client + SSR build
```
