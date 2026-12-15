---
name: inertia-frontend
description: Builds Inertia v3, Vue 3, TypeScript, and Tailwind frontend pages and forms in a Laravel for Rust application. Use when creating or editing files under resources/js/, resources/css/, resources/views/, or wiring Inertia responses and shared props.
---

# Inertia Frontend (Vue 3 + TypeScript + Vite Plus)

Consult `<docs>/inertia.md` via `node .agents/skills/writing-laravel-rust-apps/scripts/docs-path.mjs` for Laravel Rust's server-side Inertia integration. For client-side Inertia v3 APIs, consult the official Inertia documentation and the Vue adapter. Server-side examples in other documentation may use Laravel PHP, so always verify the Rust API in the installed guide.

## Layout

- `resources/js/app.ts`: Inertia client entry point and Echo setup import.
- `resources/js/pages/`: Vue page components matching `inertia::render("Posts/Index", ...)` to `resources/js/pages/Posts/Index.vue`.
- `resources/js/pages/Error.vue`: custom Inertia error page.
- `resources/js/layouts/`: shared application and authentication layouts.
- `resources/js/components/`: reusable controls and display components.
- `resources/js/lib/`: typed JSON client and framework-independent helpers.
- `resources/js/types/`: shared TypeScript contracts.
- `resources/views/app.html`: root HTML template using the `.ts` entry and `.vue` page preloads.
- `src/http/middleware/handle_inertia_requests.rs`: shared props, encrypted history, and the error page.

SSR is disabled. Do not add SSR entry points or scripts without an explicit requirement.

## Backend-to-frontend conventions

- Render pages only through `web` routes with `HandleInertiaRequests` registered.
- Use explicit TypeScript props that match the Rust `props!` payload. Share only safe user summaries, never password hashes, remember tokens, bearer tokens, or token hashes.
- Use `HandleInertiaRequests::share` for application-wide data such as the app name and current user.
- Return redirects after mutations. Use Inertia flash data for one-time messages and check its type before rendering.
- Configure private channels in `src/routes/channels.rs` and use `@laravel/echo-vue` composables only when Reverb is configured.

## Vue, Inertia v3, and Tailwind conventions

- Use `<script setup lang="ts">` and `defineProps<Props>()` for page and component contracts.
- Import `Head`, `Link`, `Form`, `useForm`, `usePage`, and `router` from `@inertiajs/vue3`, never from React packages.
- Use Inertia `Link` for internal navigation and `Form` or `useForm` for submissions so CSRF, validation errors, processing state, and redirects work consistently.
- Keep page-only types in the page file and shared contracts under `resources/js/types/`.
- Handle undefined deferred props with a loading or empty state.
- Configure Tailwind 4 tokens in `resources/css/app.css` using `@import "tailwindcss"` and `@theme`. Do not create a Tailwind 3 configuration file.
- Preserve responsive layouts, visible keyboard focus, accessible contrast, and reduced-motion behavior. Use the existing ledger visual system rather than adding generic card layouts.

## Verification

```sh
npm run types:check
npm run check
npm test
npm run build
```

`vue-tsc` is required because Vite transpilation does not type-check Vue single-file components. Run Vitest for component behavior and the production build to verify page entries and the Vite manifest.
