<script setup lang="ts">
import { Head } from '@inertiajs/vue3';
import { useEcho } from '@laravel/echo-vue';
import { computed, ref } from 'vue';

import AppLayout from '@/layouts/AppLayout.vue';
import type { SharedPageProps } from '@/types';

type FoundationVerified = {
    user_id: number | string;
    checked_at: string;
};

const props = defineProps<SharedPageProps>();
const user = computed(() => props.auth?.user ?? null);
const checkedAt = ref<string | null>(null);

if (user.value && import.meta.env.VITE_REVERB_APP_KEY) {
    useEcho<FoundationVerified>(`users.${user.value.id}`, 'FoundationVerified', (event) => {
        checkedAt.value = event.checked_at;
    });
}
</script>

<template>
    <Head title="Overview" />

    <AppLayout>
        <section aria-labelledby="dashboard-heading" class="border-b border-rule pb-9">
            <div class="flex flex-wrap items-end justify-between gap-5">
                <div>
                    <h1 id="dashboard-heading" class="text-4xl font-semibold tracking-[-0.03em] text-ink">Overview</h1>
                    <p class="mt-3 text-lg text-slate">Your workspace at a glance.</p>
                </div>
                <p v-if="user" class="flex items-center gap-2 text-sm font-medium text-teal">
                    <span aria-hidden="true" class="h-2 w-2 rounded-full bg-teal"></span>
                    Session active
                </p>
            </div>
        </section>

        <section aria-labelledby="account-heading" class="border-b border-rule py-8">
            <div class="grid gap-6 md:grid-cols-[220px_1fr]">
                <h2 id="account-heading" class="text-lg font-medium text-ink">Account</h2>
                <dl v-if="user" class="divide-y divide-rule border-y border-rule">
                    <div class="grid gap-1 py-4 sm:grid-cols-[160px_1fr] sm:gap-6">
                        <dt class="text-sm text-slate">Name</dt>
                        <dd class="font-medium text-ink">{{ user.name }}</dd>
                    </div>
                    <div class="grid gap-1 py-4 sm:grid-cols-[160px_1fr] sm:gap-6">
                        <dt class="text-sm text-slate">Email</dt>
                        <dd class="text-ink">{{ user.email }}</dd>
                    </div>
                    <div class="grid gap-1 py-4 sm:grid-cols-[160px_1fr] sm:gap-6">
                        <dt class="text-sm text-slate">Account reference</dt>
                        <dd class="font-mono text-sm text-ink">USR-{{ user.id }}</dd>
                    </div>
                    <div class="grid gap-1 py-4 sm:grid-cols-[160px_1fr] sm:gap-6">
                        <dt class="text-sm text-slate">Email status</dt>
                        <dd :class="user.email_verified_at ? 'text-teal' : 'text-slate'" class="text-sm font-medium">
                            {{ user.email_verified_at ? 'Verified' : 'Verification pending' }}
                        </dd>
                    </div>
                </dl>
                <p v-else class="border-y border-rule py-5 text-slate">
                    Account details are not available in this response.
                </p>
            </div>
        </section>

        <section aria-labelledby="verification-heading" class="border-b border-rule py-8">
            <div class="grid gap-6 md:grid-cols-[220px_1fr]">
                <h2 id="verification-heading" class="text-lg font-medium text-ink">Foundation verification</h2>
                <div class="border-y border-rule py-5">
                    <p v-if="checkedAt" class="font-mono text-sm text-teal">Verified {{ checkedAt }}</p>
                    <p v-else class="text-slate">No verification broadcast received in this session.</p>
                </div>
            </div>
        </section>

        <section aria-labelledby="activity-heading" class="py-8">
            <div class="grid gap-6 md:grid-cols-[220px_1fr]">
                <h2 id="activity-heading" class="text-lg font-medium text-ink">Recent activity</h2>
                <div class="border-y border-rule py-7">
                    <p class="font-medium text-ink">No activity recorded yet.</p>
                    <p class="mt-2 max-w-xl leading-7 text-slate">
                        New workspace events will appear here as your application starts recording them.
                    </p>
                </div>
            </div>
        </section>
    </AppLayout>
</template>
