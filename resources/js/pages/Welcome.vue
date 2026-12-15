<script setup lang="ts">
import { Head, Link } from '@inertiajs/vue3';
import { computed } from 'vue';

import BrandMark from '@/components/BrandMark.vue';
import type { SharedPageProps } from '@/types';

const props = defineProps<SharedPageProps & { laravelVersion?: string }>();
const appName = computed(() => props.name ?? 'AgentLedger');
const user = computed(() => props.auth?.user ?? null);
</script>

<template>
    <Head title="Welcome" />

    <div class="min-h-screen bg-cloud">
        <header class="border-b border-rule">
            <div class="mx-auto flex min-h-20 w-full max-w-6xl items-center justify-between gap-6 px-6 py-4 lg:px-8">
                <Link href="/" :aria-label="`${appName} home`" class="inline-flex">
                    <BrandMark :name="appName" />
                </Link>
                <nav aria-label="Account navigation" class="flex items-center gap-5 text-sm">
                    <template v-if="user">
                        <Link href="/dashboard" class="font-medium text-teal underline-offset-4 hover:underline">
                            Open dashboard
                        </Link>
                    </template>
                    <template v-else>
                        <Link href="/login" class="font-medium text-ink underline-offset-4 hover:underline"
                            >Sign in</Link
                        >
                        <Link
                            href="/register"
                            class="hidden font-medium text-ink underline-offset-4 hover:underline sm:inline"
                        >
                            Create account
                        </Link>
                    </template>
                </nav>
            </div>
        </header>

        <main class="mx-auto w-full max-w-6xl px-6 lg:px-8">
            <section class="max-w-3xl py-16 sm:py-24">
                <div class="mb-7 flex items-center gap-2.5 text-sm font-medium text-teal">
                    <span aria-hidden="true" class="h-2 w-2 rounded-full bg-teal"></span>
                    Workspace foundation ready
                </div>
                <h1 class="max-w-2xl text-4xl font-semibold leading-[1.08] tracking-[-0.035em] text-ink sm:text-6xl">
                    A clear operational record, without the noise.
                </h1>
                <p class="mt-7 max-w-xl text-lg leading-8 text-slate">
                    {{ appName }} gives your team a calm place to follow activity, confirm what changed, and decide what
                    needs attention next.
                </p>
                <div class="mt-9 flex flex-wrap items-center gap-5">
                    <Link
                        :href="user ? '/dashboard' : '/login'"
                        class="inline-flex min-h-11 items-center border border-teal bg-teal px-5 py-2.5 text-sm font-semibold text-white transition-colors hover:border-[#0D625C] hover:bg-[#0D625C]"
                    >
                        {{ user ? 'Open dashboard' : 'Sign in to your workspace' }}
                    </Link>
                    <Link
                        v-if="!user"
                        href="/register"
                        class="min-h-11 py-2.5 text-sm font-semibold text-ink underline decoration-rule underline-offset-4 hover:decoration-ink"
                    >
                        Create an account
                    </Link>
                </div>
            </section>

            <section aria-labelledby="foundation-heading" class="border-t border-rule">
                <h2 id="foundation-heading" class="sr-only">Application foundation</h2>
                <div class="grid gap-3 border-b border-rule py-7 md:grid-cols-[220px_1fr] md:gap-8">
                    <h3 class="font-medium text-ink">Account access</h3>
                    <p class="max-w-2xl leading-7 text-slate">
                        Focused registration and sign-in flows keep account details legible and validation close to the
                        field that needs attention.
                    </p>
                </div>
                <div class="grid gap-3 border-b border-rule py-7 md:grid-cols-[220px_1fr] md:gap-8">
                    <h3 class="font-medium text-ink">Consistent responses</h3>
                    <p class="max-w-2xl leading-7 text-slate">
                        A typed API client handles successful data and structured errors, including request references
                        for support and troubleshooting.
                    </p>
                </div>
                <div class="grid gap-3 border-b border-rule py-7 md:grid-cols-[220px_1fr] md:gap-8">
                    <h3 class="font-medium text-ink">Realtime when needed</h3>
                    <p class="max-w-2xl leading-7 text-slate">
                        Reverb is ready for live updates when configured. The workspace remains usable while a
                        connection is unavailable.
                    </p>
                </div>
            </section>
        </main>

        <footer
            class="mx-auto flex w-full max-w-6xl flex-wrap justify-between gap-3 px-6 py-8 text-sm text-slate lg:px-8"
        >
            <span>{{ appName }}</span>
            <span v-if="laravelVersion">Laravel Rust {{ laravelVersion }}</span>
        </footer>
    </div>
</template>
