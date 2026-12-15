import { configureEcho } from '@laravel/echo-vue';

const reverbKey = import.meta.env.VITE_REVERB_APP_KEY;

if (reverbKey) {
    configureEcho({
        broadcaster: 'reverb',
        key: reverbKey,
        namespace: false,
    });
}
