import { mount } from '@vue/test-utils';
import { describe, expect, it, vi } from 'vitest';

import ErrorPage from '../../resources/js/pages/Error.vue';

vi.mock('@inertiajs/vue3', () => ({
    Head: { template: '<span />' },
    Link: {
        props: ['href'],
        template: '<a :href="href"><slot /></a>',
    },
}));

function renderError(status: number, message: string) {
    return mount(ErrorPage, {
        props: {
            error: { status, message },
            name: 'AgentLedger',
        },
    });
}

describe('Error page', () => {
    it('renders the server status, message, and a route home', () => {
        const wrapper = renderError(404, 'The requested record does not exist.');

        expect(wrapper.get('h1').text()).toBe('We could not find that page.');
        expect(wrapper.text()).toContain('HTTP 404');
        expect(wrapper.text()).toContain('The requested record does not exist.');
        expect(wrapper.findAll('a[href="/"]').some((link) => link.text() === 'Return home')).toBe(true);
    });

    it('uses a useful heading for server failures', () => {
        const wrapper = renderError(500, 'The server could not complete the request.');

        expect(wrapper.get('h1').text()).toBe('We could not complete that request.');
    });
});
