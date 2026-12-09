
CREATE TABLE users (
                       id UUID PRIMARY KEY DEFAULT gen_random_uuid(),

                       username VARCHAR(100) NOT NULL UNIQUE,

                       email VARCHAR(255) NOT NULL UNIQUE,

                       password_hash TEXT NOT NULL,

                       role VARCHAR(20) NOT NULL DEFAULT 'reader'
                           CHECK (role IN ('admin', 'author', 'reader')),

                       created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),

                       updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
