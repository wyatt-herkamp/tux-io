-- Add migration script here
CREATE TABLE IF NOT EXISTS buckets(
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name TEXT NOT NULL,
    host TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);