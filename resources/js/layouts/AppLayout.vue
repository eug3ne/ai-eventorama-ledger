<script setup lang="ts">
import { Link, router, usePage } from '@inertiajs/vue3';
import { computed } from 'vue';

import BrandMark from '@/components/BrandMark.vue';
import FlashMessage from '@/components/FlashMessage.vue';
import type { SharedPageProps } from '@/types';

const page = usePage<SharedPageProps>();
const appName = computed(() => page.props.name ?? 'AgentLedger');
const user = computed(() => page.props.auth?.user ?? null);
const onDashboard = computed(() => page.url.startsWith('/dashboard'));

function logout() {
    router.post('/logout');
}
</script>

<template>
    <div class="min-h-screen bg-cloud">
        <a
            href="#main-content"
            class="absolute left-4 top-2 z-50 -translate-y-20 bg-ink px-4 py-2 text-white focus:translate-y-0"
        >
            Skip to content
        </a>
        <header class="border-b border-rule bg-cloud">
            <div class="mx-auto flex min-h-20 w-full max-w-6xl items-center gap-6 px-6 py-4 lg:px-8">
                <Link href="/dashboard" :aria-label="`${appName} dashboard`" class="inline-flex shrink-0">
                    <BrandMark :name="appName" />
                </Link>
                <nav aria-label="Main navigation" class="hidden border-l border-rule pl-6 sm:block">
                    <Link
                        href="/dashboard"
                        :aria-current="onDashboard ? 'page' : undefined"
                        class="text-sm font-medium text-ink underline decoration-teal decoration-2 underline-offset-8"
                    >
                        Overview
                    </Link>
                </nav>
                <div class="ml-auto flex items-center gap-4 sm:gap-6">
                    <div v-if="user" class="hidden text-right sm:block">
                        <p class="text-sm font-medium text-ink">{{ user.name }}</p>
                        <p class="text-xs text-slate">{{ user.email }}</p>
                    </div>
                    <form @submit.prevent="logout">
                        <button
                            type="submit"
                            class="min-h-11 text-sm font-medium text-slate underline decoration-rule underline-offset-4 hover:text-ink hover:decoration-ink"
                        >
                            Sign out
                        </button>
                    </form>
                </div>
            </div>
        </header>

        <div class="mx-auto w-full max-w-6xl px-6 lg:px-8">
            <FlashMessage class="mt-6" />
        </div>
        <main id="main-content" class="mx-auto w-full max-w-6xl px-6 py-10 sm:py-14 lg:px-8">
            <slot />
        </main>
    </div>
</template>
