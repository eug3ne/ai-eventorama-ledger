<script setup lang="ts">
import { computed, useId } from 'vue';

const props = defineProps<{
    id?: string;
    label: string;
    modelValue: boolean;
    error?: string;
}>();

const emit = defineEmits<{
    'update:modelValue': [value: boolean];
}>();

const generatedId = useId();
const inputId = computed(() => props.id ?? `checkbox-${generatedId}`);
const errorId = computed(() => `${inputId.value}-error`);

function updateValue(event: Event) {
    emit('update:modelValue', (event.target as HTMLInputElement).checked);
}
</script>

<template>
    <div class="space-y-2">
        <div class="flex items-center gap-2.5">
            <input
                :id="inputId"
                type="checkbox"
                :checked="modelValue"
                :aria-invalid="error ? true : undefined"
                :aria-describedby="error ? errorId : undefined"
                class="h-4 w-4 rounded-none border-rule accent-teal"
                @change="updateValue"
            />
            <label :for="inputId" class="text-sm text-ink">{{ label }}</label>
        </div>
        <p v-if="error" :id="errorId" role="alert" class="text-sm text-amber">{{ error }}</p>
    </div>
</template>
