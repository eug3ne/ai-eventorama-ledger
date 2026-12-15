<script setup lang="ts">
import { computed, useId } from 'vue';

defineOptions({ inheritAttrs: false });

const props = withDefaults(
    defineProps<{
        id?: string;
        label: string;
        modelValue: string | number;
        error?: string;
        hint?: string;
        type?: string;
    }>(),
    { type: 'text' },
);

const emit = defineEmits<{
    'update:modelValue': [value: string];
}>();

const generatedId = useId();
const inputId = computed(() => props.id ?? `field-${generatedId}`);
const descriptionId = computed(() => `${inputId.value}-description`);

function updateValue(event: Event) {
    emit('update:modelValue', (event.target as HTMLInputElement).value);
}
</script>

<template>
    <div class="space-y-2">
        <label :for="inputId" class="block text-sm font-medium text-ink">{{ label }}</label>
        <input
            :id="inputId"
            v-bind="$attrs"
            :type="type"
            :value="modelValue"
            :aria-invalid="error ? true : undefined"
            :aria-describedby="error || hint ? descriptionId : undefined"
            class="block w-full rounded-none border border-rule bg-white px-3.5 py-2.5 text-ink shadow-none placeholder:text-slate/80 focus:border-teal disabled:cursor-not-allowed disabled:bg-cloud disabled:text-slate"
            @input="updateValue"
        />
        <p v-if="error" :id="descriptionId" role="alert" class="text-sm text-amber">{{ error }}</p>
        <p v-else-if="hint" :id="descriptionId" class="text-sm text-slate">{{ hint }}</p>
    </div>
</template>
