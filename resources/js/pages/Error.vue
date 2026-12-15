<script setup lang="ts">
import { Head, Link } from '@inertiajs/vue3';
import { computed } from 'vue';

import BrandMark from '@/components/BrandMark.vue';

const props = defineProps<{
    error: {
        status: number;
        message: string;
    };
    name?: string;
}>();

const appName = computed(() => props.name ?? 'AgentLedger');
const title = computed(() => {
    switch (props.error.status) {
        case 403:
            return 'This page is not available to you.';
        case 404:
            return 'We could not find that page.';
        case 419:
            return 'Your session has expired.';
        case 503:
            return 'The workspace is temporarily unavailable.';
        default:
            return 'We could not complete that request.';
    }
});
</script>

<template>
    <Head :title="`${error.status} ${title}`" />

    <div class="min-h-screen bg-cloud">
        <header class="border-b border-rule">
            <div class="mx-auto w-full max-w-5xl px-6 py-6 lg:px-8">
                <Link href="/" :aria-label="`${appName} home`" class="inline-flex">
                    <BrandMark :name="appName" />
                </Link>
            </div>
        </header>
        <main class="mx-auto w-full max-w-5xl px-6 py-16 sm:py-24 lg:px-8">
            <div class="max-w-2xl">
                <p class="font-mono text-sm font-medium text-slate">HTTP {{ error.status }}</p>
                <h1 class="mt-5 text-4xl font-semibold tracking-[-0.03em] text-ink sm:text-5xl">{{ title }}</h1>
                <p class="mt-6 text-lg leading-8 text-slate">{{ error.message }}</p>
                <div class="mt-9 border-t border-rule pt-7">
                    <Link
                        href="/"
                        class="inline-flex min-h-11 items-center border border-teal bg-teal px-5 py-2.5 text-sm font-semibold text-white transition-colors hover:border-[#0D625C] hover:bg-[#0D625C]"
                    >
                        Return home
                    </Link>
                </div>
            </div>
        </main>
    </div>
</template>
