export interface UserSummary {
    id: number | string;
    name: string;
    email: string;
    email_verified_at?: string | null;
}

export interface AuthProps {
    user: UserSummary | null;
}

export interface SharedPageProps {
    [key: string]: unknown;

    name?: string;
    auth?: AuthProps;
    status?: string | null;
}
