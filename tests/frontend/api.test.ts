import { afterEach, describe, expect, it, vi } from 'vitest';

import { api, ApiRequestError, request } from '@/lib/api';

afterEach(() => {
    vi.unstubAllGlobals();
});

describe('API client', () => {
    it('unwraps successful data envelopes', async () => {
        const fetchMock = vi.fn().mockResolvedValue({
            ok: true,
            status: 200,
            headers: new Headers(),
            json: async () => ({ data: { id: 7, reference: 'EVT-007' } }),
        });
        vi.stubGlobal('fetch', fetchMock);

        await expect(api.get<{ id: number; reference: string }>('/api/events/7')).resolves.toEqual({
            id: 7,
            reference: 'EVT-007',
        });

        const options = fetchMock.mock.calls[0]?.[1] as RequestInit;
        expect(options.method).toBe('GET');
        expect((options.headers as Headers).get('Accept')).toBe('application/json');
    });

    it('serializes JSON request bodies', async () => {
        const fetchMock = vi.fn().mockResolvedValue({
            ok: true,
            status: 201,
            headers: new Headers(),
            json: async () => ({ data: { id: 8 } }),
        });
        vi.stubGlobal('fetch', fetchMock);

        await api.post('/api/events', { title: 'Deployment approved' });

        const options = fetchMock.mock.calls[0]?.[1] as RequestInit;
        expect(options.body).toBe('{"title":"Deployment approved"}');
        expect((options.headers as Headers).get('Content-Type')).toBe('application/json');
    });

    it('raises structured server errors with their request reference', async () => {
        vi.stubGlobal(
            'fetch',
            vi.fn().mockResolvedValue({
                ok: false,
                status: 422,
                headers: new Headers(),
                json: async () => ({
                    error: {
                        code: 'validation_failed',
                        message: 'The event could not be saved.',
                        details: { title: ['Title is required.'] },
                        request_id: 'req_123',
                    },
                }),
            }),
        );

        const error = await request('/api/events', { method: 'POST' }).catch((reason: unknown) => reason);

        expect(error).toBeInstanceOf(ApiRequestError);
        expect(error).toMatchObject({
            code: 'validation_failed',
            message: 'The event could not be saved.',
            details: { title: ['Title is required.'] },
            requestId: 'req_123',
            status: 422,
        });
    });
});
