<script setup lang="ts">
import { Head } from '@inertiajs/vue3';
import { reactive } from 'vue';

type FormData = {
    name: string;
    email: string;
    password: string;
};

const form = reactive<FormData>({ name: '', email: '', password: '' });

const submit = () => {
    // Submit logic here
    console.log('Admin registration submitted:', form);
};
</script>

<template>
    <Head title="Admin Registration" />
    <div class="min-h-screen bg-gray-100 flex items-center justify-center">
        <div class="bg-white p-8 rounded-lg shadow-md w-full max-w-md">
            <h1 class="text-2xl font-bold mb-6 text-center">Admin Registration</h1>
            <form @submit.prevent="submit">
                <div class="mb-4">
                    <label for="name" class="block text-gray-700 text-sm font-medium mb-2">Name</label>
                    <input
                        v-model="form.name"
                        id="name"
                        type="text"
                        placeholder="Name"
                        class="w-full px-3 py-2 border rounded-lg shadow-sm focus:outline-none focus:ring-2 focus:ring-blue-500"
                    />
                </div>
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
                    Register
                </button>
            </form>
        </div>
    </div>
</template>
