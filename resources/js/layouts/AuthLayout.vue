<script setup lang="ts">
import { Link, usePage } from '@inertiajs/vue3';
import { computed } from 'vue';

import BrandMark from '@/components/BrandMark.vue';
import FlashMessage from '@/components/FlashMessage.vue';
import type { SharedPageProps } from '@/types';

const page = usePage<SharedPageProps>();
const appName = computed(() => page.props.name ?? 'AgentLedger');
</script>

<template>
    <div class="min-h-screen bg-cloud">
        <a
            href="#auth-content"
            class="absolute left-4 top-2 z-50 -translate-y-20 bg-ink px-4 py-2 text-white focus:translate-y-0"
        >
            Skip to content
        </a>
        <div class="mx-auto flex min-h-screen w-full max-w-md flex-col px-6 py-8 sm:px-8">
            <header class="border-b border-rule pb-6">
                <Link href="/" :aria-label="`${appName} home`" class="inline-flex">
                    <BrandMark :name="appName" />
                </Link>
            </header>

            <main id="auth-content" class="flex flex-1 flex-col justify-center py-12">
                <FlashMessage class="mb-8" />
                <slot />
            </main>

            <footer class="border-t border-rule pt-5 text-sm text-slate">
                <Link href="/" class="underline decoration-rule underline-offset-4 hover:text-ink hover:decoration-ink">
                    Back to home
                </Link>
            </footer>
        </div>
    </div>
</template>
