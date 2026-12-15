<script setup lang="ts">
import { usePage } from '@inertiajs/vue3';
import { computed } from 'vue';

import type { SharedPageProps } from '@/types';

const page = usePage<SharedPageProps>();
const message = computed(() => {
    if (typeof page.flash.error === 'string') {
        return { text: page.flash.error, error: true };
    }

    if (typeof page.flash.toast === 'string') {
        return { text: page.flash.toast, error: false };
    }

    if (typeof page.props.status === 'string') {
        return { text: page.props.status, error: false };
    }

    return null;
});
</script>

<template>
    <div
        v-if="message"
        :role="message.error ? 'alert' : 'status'"
        :class="message.error ? 'border-amber' : 'border-teal'"
        class="border-l-2 bg-white px-4 py-3 text-sm text-ink"
    >
        {{ message.text }}
    </div>
</template>
