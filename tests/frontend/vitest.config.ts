import { fileURLToPath } from 'node:url';

import vue from '@vitejs/plugin-vue';
import { defineConfig } from 'vitest/config';

const projectRoot = fileURLToPath(new URL('../..', import.meta.url));

export default defineConfig({
    root: projectRoot,
    plugins: [vue()],
    resolve: {
        alias: {
            '@': fileURLToPath(new URL('../../resources/js', import.meta.url)),
        },
    },
    test: {
        environment: 'jsdom',
        include: ['tests/frontend/**/*.test.ts'],
    },
});
