<script setup lang="ts">
import { Head, Link, useForm } from '@inertiajs/vue3';

import SubmitButton from '@/components/form/SubmitButton.vue';
import TextInput from '@/components/form/TextInput.vue';
import AuthLayout from '@/layouts/AuthLayout.vue';

const form = useForm({
    name: '',
    email: '',
    password: '',
    password_confirmation: '',
});

function submit() {
    form.post('/register', {
        onFinish: () => form.reset('password', 'password_confirmation'),
    });
}
</script>

<template>
    <Head title="Create account" />

    <AuthLayout>
        <section aria-labelledby="register-heading">
            <h1 id="register-heading" class="text-3xl font-semibold tracking-[-0.025em] text-ink">
                Create your account
            </h1>
            <p class="mt-3 leading-7 text-slate">Start with the details you will use to sign in.</p>

            <form class="mt-9 space-y-6" @submit.prevent="submit">
                <TextInput
                    id="name"
                    v-model="form.name"
                    label="Name"
                    autocomplete="name"
                    required
                    autofocus
                    :error="form.errors.name"
                />
                <TextInput
                    id="email"
                    v-model="form.email"
                    label="Email address"
                    type="email"
                    autocomplete="email"
                    inputmode="email"
                    required
                    :error="form.errors.email"
                />
                <TextInput
                    id="password"
                    v-model="form.password"
                    label="Password"
                    type="password"
                    autocomplete="new-password"
                    required
                    :error="form.errors.password"
                />
                <TextInput
                    id="password_confirmation"
                    v-model="form.password_confirmation"
                    label="Confirm password"
                    type="password"
                    autocomplete="new-password"
                    required
                    :error="form.errors.password_confirmation"
                />
                <SubmitButton :loading="form.processing" loading-label="Creating account…" class="w-full">
                    Create account
                </SubmitButton>
            </form>

            <p class="mt-8 border-t border-rule pt-6 text-sm text-slate">
                Already have an account?
                <Link
                    href="/login"
                    class="font-medium text-ink underline decoration-rule underline-offset-4 hover:decoration-ink"
                >
                    Sign in
                </Link>
            </p>
        </section>
    </AuthLayout>
</template>
