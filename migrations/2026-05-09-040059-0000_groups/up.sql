-- Your SQL goes here
CREATE TYPE "GroupType" AS ENUM ('TRIP', 'COUPLE', 'HOME', 'OTHER');

CREATE TABLE groups (
    id UUID PRIMARY KEY,
    name TEXT NOT NULL,
    group_link TEXT NOT NULL UNIQUE,
    group_type "GroupType" NOT NULL DEFAULT 'OTHER',
    currency TEXT NOT NULL,
    created_by_user_id UUID NOT NULL,
    CONSTRAINT fk_created_by FOREIGN KEY(created_by_user_id) REFERENCES users(id),
    created_at TIMESTAMP(3) NOT NULL DEFAULT CURRENT_TIMESTAMP,
    deleted_at TIMESTAMP(3)
);

CREATE INDEX group_link_key ON groups(group_link);
