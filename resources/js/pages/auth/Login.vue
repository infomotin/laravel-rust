<script setup lang="ts">
import { Head } from '@inertiajs/vue3';
import { reactive } from 'vue';

type LoginData = {
    email: string;
    password: string;
};

const form = reactive<LoginData>({ email: '', password: '' });

const submit = () => {
    console.log('Login submitted:', form);
};
</script>

<template>
    <Head title="Login" />
    <div class="min-h-screen bg-gray-100 flex items-center justify-center">
        <div class="bg-white p-8 rounded-lg shadow-md w-full max-w-md">
            <h1 class="text-2xl font-bold mb-6 text-center">Login</h1>
            <form @submit.prevent="submit">
                <div class="mb-4">
                    <label for="email" class="block text-gray-700 text-sm font-medium mb-2">Email</label>
                    <input
                        v-model="form.email"
                        id="email"
                        type="email"
                        placeholder="Email"
                        class="w-full px-3 py-2 border rounded-lg shadow-sm focus:outline-none focus:ring-2 focus:ring-blue-500"
                    />
                </div>
                <div class="mb-6">
                    <label for="password" class="block text-gray-700 text-sm font-medium mb-2">Password</label>
                    <input
                        v-model="form.password"
                        id="password"
                        type="password"
                        placeholder="Password"
                        class="w-full px-3 py-2 border rounded-lg shadow-sm focus:outline-none focus:ring-2 focus:ring-blue-500"
                    />
                </div>
                <button
                    type="submit"
                    class="w-full bg-blue-600 text-white py-2 px-4 rounded-lg hover:bg-blue-700 focus:outline-none focus:ring-2 focus:ring-blue-500"
                >
                    Login
                </button>
                <p class="mt-4 text-center text-sm text-gray-600">
                    Don't have an account? <a href="#" class="text-blue-600 hover:underline">Register</a>
                </p>
            </form>
        </div>
    </div>
</template>
