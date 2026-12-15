<script setup lang="ts">
withDefaults(
    defineProps<{
        disabled?: boolean;
        loading?: boolean;
        loadingLabel?: string;
    }>(),
    { loadingLabel: 'Working…' },
);
</script>

<template>
    <button
        type="submit"
        :disabled="disabled || loading"
        :aria-busy="loading"
        class="inline-flex min-h-11 items-center justify-center border border-teal bg-teal px-5 py-2.5 text-sm font-semibold text-white transition-colors hover:border-[#0D625C] hover:bg-[#0D625C] disabled:cursor-not-allowed disabled:opacity-60"
    >
        {{ loading ? loadingLabel : '' }}
        <slot v-if="!loading" />
    </button>
</template>
