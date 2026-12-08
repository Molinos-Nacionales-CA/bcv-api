import tailwindcss from '@tailwindcss/vite';
import laravel from 'laravel-vite-plugin';
import { defineConfig } from 'vite';

export default defineConfig({
    plugins: [
        laravel({
            input: ['resources/css/app.css', 'resources/js/app.ts'],
            refresh: ['resources/views/**'],
            // Laravel Rust serves the app over HTTP; nginx/OrbStack terminate TLS later.
            detectTls: false,
        }),
        tailwindcss(),
    ],
    server: {
        host: '0.0.0.0',
        port: 5174,
        strictPort: true,
        origin: 'http://localhost:5174',
        hmr: { host: 'localhost' },
        cors: {
            origin: [
                /^https?:\/\/localhost(:\d+)?$/,
                /^https?:\/\/127\.0\.0\.1(:\d+)?$/,
                /^https?:\/\/.*\.orb\.local(:\d+)?$/,
            ],
        },
        watch: {
            ignored: ['**/storage/**', '**/target/**', '**/node_modules/**'],
        },
    },
});
