-- Add up migration script here
CREATE TABLE jobs (
    id            CHAR(36)     PRIMARY KEY,
    name          VARCHAR(255) NOT NULL,
    payload       TEXT         NOT NULL,
    status        VARCHAR(16)  NOT NULL DEFAULT 'pending',  -- pending | running | done | failed
    attempts      INT UNSIGNED NOT NULL DEFAULT 0,
    max_attempts  INT UNSIGNED NOT NULL DEFAULT 3,
    available_at  DATETIME(3)  NOT NULL DEFAULT CURRENT_TIMESTAMP(3),
    reserved_at   DATETIME(3)  NULL,
    finished_at   DATETIME(3)  NULL,
    last_error    TEXT         NULL,
    INDEX idx_jobs_pick (status, available_at)
);
