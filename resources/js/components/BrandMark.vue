<script setup lang="ts">
withDefaults(defineProps<{ name?: string }>(), { name: 'AgentLedger' });
</script>

<template>
    <span class="inline-flex items-center gap-3 text-ink">
        <span aria-hidden="true" class="flex h-8 w-8 flex-col justify-center gap-1.5 border border-ink px-1.5">
            <span class="block h-px w-full bg-ink"></span>
            <span class="block h-px w-3/4 bg-ink"></span>
            <span class="block h-0.5 w-full bg-teal"></span>
        </span>
        <span class="text-lg font-semibold tracking-[-0.01em]">{{ name }}</span>
    </span>
</template>
