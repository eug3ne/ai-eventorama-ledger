export interface ApiSuccess<T> {
    data: T;
}

export interface ApiErrorBody {
    error: {
        code: string;
        message: string;
        details?: unknown;
        request_id: string;
    };
}

export class ApiRequestError extends Error {
    readonly code: string;
    readonly details?: unknown;
    readonly requestId: string;
    readonly status: number;

    constructor(error: ApiErrorBody['error'], status: number) {
        super(error.message);
        this.name = 'ApiRequestError';
        this.code = error.code;
        this.details = error.details;
        this.requestId = error.request_id;
        this.status = status;
    }
}

function isRecord(value: unknown): value is Record<string, unknown> {
    return typeof value === 'object' && value !== null;
}

function isApiErrorBody(value: unknown): value is ApiErrorBody {
    if (!isRecord(value) || !isRecord(value.error)) {
        return false;
    }

    return (
        typeof value.error.code === 'string' &&
        typeof value.error.message === 'string' &&
        typeof value.error.request_id === 'string'
    );
}

export async function request<T>(path: string, options: RequestInit = {}): Promise<T> {
    const headers = new Headers(options.headers);
    headers.set('Accept', 'application/json');

    if (options.body !== undefined && !headers.has('Content-Type')) {
        headers.set('Content-Type', 'application/json');
    }

    const response = await fetch(path, { ...options, headers });
    const payload: unknown = await response.json().catch(() => null);

    if (isApiErrorBody(payload)) {
        throw new ApiRequestError(payload.error, response.status);
    }

    if (!response.ok) {
        throw new ApiRequestError(
            {
                code: 'http_error',
                message: `The request failed with status ${response.status}.`,
                request_id: response.headers.get('X-Request-Id') ?? 'unavailable',
            },
            response.status,
        );
    }

    if (!isRecord(payload) || !('data' in payload)) {
        throw new ApiRequestError(
            {
                code: 'invalid_response',
                message: 'The server returned an unexpected response.',
                request_id: response.headers.get('X-Request-Id') ?? 'unavailable',
            },
            response.status,
        );
    }

    return payload.data as T;
}

export const api = {
    get<T>(path: string, options: RequestInit = {}) {
        return request<T>(path, { ...options, method: 'GET' });
    },
    post<T>(path: string, body?: unknown, options: RequestInit = {}) {
        return request<T>(path, {
            ...options,
            method: 'POST',
            body: body === undefined ? undefined : JSON.stringify(body),
        });
    },
};
