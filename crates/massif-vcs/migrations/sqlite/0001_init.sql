-- The versions of one map: commits, the tiles each changed (by their
-- fingerprints; the tiles themselves are files, see blobs.rs), branches.
CREATE TABLE commits (
    id BLOB PRIMARY KEY,
    author TEXT NOT NULL,
    message TEXT NOT NULL,
    branch TEXT NOT NULL,
    created INTEGER NOT NULL,
    registry BLOB NOT NULL
);
CREATE TABLE commit_parents (
    commit_id BLOB NOT NULL REFERENCES commits (id),
    ord INTEGER NOT NULL,
    parent_id BLOB NOT NULL,
    PRIMARY KEY (commit_id, ord)
);
CREATE TABLE commit_tiles (
    commit_id BLOB NOT NULL REFERENCES commits (id),
    dim INTEGER NOT NULL,
    level INTEGER NOT NULL,
    kind TEXT NOT NULL,
    x INTEGER NOT NULL,
    z INTEGER NOT NULL,
    before_hash BLOB,
    after_hash BLOB,
    PRIMARY KEY (commit_id, dim, level, x, z)
);
CREATE INDEX commit_tiles_at ON commit_tiles (dim, x, z);
CREATE TABLE branches (
    name TEXT PRIMARY KEY,
    head BLOB NOT NULL REFERENCES commits (id)
);
