import '../css/app.css';
import { createInertiaApp } from '@inertiajs/vue3';
import { createApp, h } from 'vue';

createInertiaApp({
    serverHead: true,
    progress: {
        color: '#F53003',
    },
});

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
    });
}