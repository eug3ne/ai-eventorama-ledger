<script setup lang="ts">
import { Head, Link, useForm } from '@inertiajs/vue3';

import CheckboxInput from '@/components/form/CheckboxInput.vue';
import SubmitButton from '@/components/form/SubmitButton.vue';
import TextInput from '@/components/form/TextInput.vue';
import AuthLayout from '@/layouts/AuthLayout.vue';

const form = useForm({
    email: '',
    password: '',
    remember: false,
});

function submit() {
    form.post('/login', {
        onFinish: () => form.reset('password'),
    });
}
</script>

<template>
    <Head title="Sign in" />

    <AuthLayout>
        <section aria-labelledby="login-heading">
            <h1 id="login-heading" class="text-3xl font-semibold tracking-[-0.025em] text-ink">Welcome back</h1>
            <p class="mt-3 leading-7 text-slate">Sign in to return to your operational record.</p>

            <form class="mt-9 space-y-6" @submit.prevent="submit">
                <TextInput
                    id="email"
                    v-model="form.email"
                    label="Email address"
                    type="email"
                    autocomplete="email"
                    inputmode="email"
                    required
                    autofocus
                    :error="form.errors.email"
                />
                <TextInput
                    id="password"
                    v-model="form.password"
                    label="Password"
                    type="password"
                    autocomplete="current-password"
                    required
                    :error="form.errors.password"
                />
                <CheckboxInput id="remember" v-model="form.remember" label="Keep me signed in" />
                <SubmitButton :loading="form.processing" loading-label="Signing in…" class="w-full">
                    Sign in
                </SubmitButton>
            </form>

            <p class="mt-8 border-t border-rule pt-6 text-sm text-slate">
                New to this workspace?
                <Link
                    href="/register"
                    class="font-medium text-ink underline decoration-rule underline-offset-4 hover:decoration-ink"
                >
                    Create an account
                </Link>
            </p>
        </section>
    </AuthLayout>
</template>
