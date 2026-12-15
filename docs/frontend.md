# Frontend

## Stack and conventions

The frontend uses Vue 3, TypeScript, Inertia 3.8, Vite Plus 1.8, and Tailwind CSS 4. SSR is disabled. Page names map from `inertia::render("Dashboard", ...)` to `resources/js/pages/Dashboard.vue`.

Use `<script setup lang="ts">` and explicit props. Use Inertia links and forms for browser navigation and submissions, with server-provided validation errors. The small client in `resources/js/lib/api.ts` is reserved for true JSON API calls and follows the shared `{ data: ... }` and `{ error: ... }` contracts.

Run all frontend gates after changes:

```sh
npm run check
npm run types:check
npm test
npm run build
```

`vue-tsc` checks Vue single-file components. Vitest and Vue Test Utils cover the API client and reusable pages. Reverb setup is side-effect free until an application key exists, and the dashboard subscribes to the current user's private channel only when configured.

## Visual system

The shell is a quiet operations ledger with ruled rows, left-aligned content, a narrow authentication flow, and one verification accent. It avoids a generic card dashboard and decorative animation.

Colors:

- Cloud `#F7F8FA`: page background
- Ink `#17212B`: primary text
- Slate `#5B6774`: secondary text
- Rule `#D8DEE5`: structural borders
- Teal `#0F766E`: verification and active status
- Amber `#B45309`: warnings

Source Sans 3 is the interface family. IBM Plex Mono is reserved for identifiers, keys, and hashes. Fonts are self-hosted through Fontsource. Preserve keyboard focus, responsive layouts, accessible contrast, plain-language errors, and reduced-motion behavior.
