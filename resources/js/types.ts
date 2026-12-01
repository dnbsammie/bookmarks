export interface Bookmark {
    id: number;
    title: string;
    url: string;
    description: string | null;
    created_at: string;
    updated_at: string;
}

export interface SharedProps {
    name: string;
    status: string | null;
    [key: string]: unknown;
}
