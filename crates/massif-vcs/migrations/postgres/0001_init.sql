-- The versions of one map on a server, in the map's own schema. The tiles
-- are kept here too, whole and compressed, once each by fingerprint, so
-- that the server is all two computers need in common.
CREATE TABLE blobs (
    hash BYTEA PRIMARY KEY,
    data BYTEA NOT NULL
);
CREATE TABLE commits (
    id BYTEA PRIMARY KEY,
    author TEXT NOT NULL,
    message TEXT NOT NULL,
    branch TEXT NOT NULL,
    created BIGINT NOT NULL,
    registry BYTEA NOT NULL
);
CREATE TABLE commit_parents (
    commit_id BYTEA NOT NULL REFERENCES commits (id),
    ord INTEGER NOT NULL,
    parent_id BYTEA NOT NULL,
    PRIMARY KEY (commit_id, ord)
);
CREATE TABLE commit_tiles (
    commit_id BYTEA NOT NULL REFERENCES commits (id),
    dim INTEGER NOT NULL,
    level BIGINT NOT NULL,
    kind TEXT NOT NULL,
    x INTEGER NOT NULL,
    z INTEGER NOT NULL,
    before_hash BYTEA,
    after_hash BYTEA,
    PRIMARY KEY (commit_id, dim, level, x, z)
);
CREATE INDEX commit_tiles_at ON commit_tiles (dim, x, z);
CREATE TABLE branches (
    name TEXT PRIMARY KEY,
    head BYTEA NOT NULL REFERENCES commits (id)
);
