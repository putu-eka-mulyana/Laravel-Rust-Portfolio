import { defineConfig } from 'vite';
import laravel from 'laravel-vite-plugin';
import { svelte } from '@sveltejs/vite-plugin-svelte';
import tailwindcss from '@tailwindcss/vite';

export default defineConfig(({ isSsrBuild }) => ({
    plugins: [
        laravel({
            input: ['resources/css/app.css', 'resources/js/app.js'],
            ssr: 'resources/js/ssr.js',
            refresh: true,
        }),
        svelte(),
        tailwindcss(),
    ],
    build: isSsrBuild ? { rollupOptions: { output: { entryFileNames: 'app.js' } } } : {},
    server: {
        watch: {
            ignored: ['**/storage/framework/views/**'],
        },
    },
}));
