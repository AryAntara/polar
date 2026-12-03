-- Replace the custom queue schema with the schema used by apalis-mysql 1.x.
-- Pending jobs in the old table are intentionally dropped.
DROP TABLE IF EXISTS jobs;
DROP TABLE IF EXISTS workers;

CREATE TABLE workers (
    id varchar(36) NOT NULL,
    worker_type varchar(200) NOT NULL,
    storage_name varchar(200) NOT NULL,
    layers VARCHAR(1000) NOT NULL DEFAULT '',
    last_seen TIMESTAMP DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
    started_at TIMESTAMP NULL,
    PRIMARY KEY (id)
) ENGINE = InnoDB DEFAULT CHARSET = utf8mb4;

CREATE INDEX Idx ON workers(id);
CREATE INDEX WTIdx ON workers(worker_type);
CREATE INDEX LSIdx ON workers(last_seen);

CREATE TABLE jobs (
    id varchar(36) NOT NULL,
    job_type varchar(200) NOT NULL,
    status varchar(20) NOT NULL DEFAULT 'Pending',
    attempts INTEGER NOT NULL DEFAULT 0,
    max_attempts INTEGER NOT NULL DEFAULT 25,
    run_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    last_result varchar(1000) DEFAULT NULL,
    lock_at TIMESTAMP NULL,
    lock_by varchar(36) DEFAULT NULL,
    done_at TIMESTAMP NULL,
    priority INTEGER NOT NULL DEFAULT 0,
    job LONGBLOB NOT NULL,
    metadata JSON NULL,
    idempotency_key varchar(36),
    PRIMARY KEY (id),
    FOREIGN KEY (lock_by) REFERENCES workers(id) ON DELETE CASCADE
) ENGINE = InnoDB DEFAULT CHARSET = utf8mb4;

CREATE INDEX job_id ON jobs(id);
CREATE INDEX job_status ON jobs(status);
CREATE INDEX LIdx ON jobs(lock_by);
CREATE INDEX JTIdx ON jobs(job_type);
CREATE INDEX JRTIdx ON jobs(run_at);
CREATE INDEX LCATIdx ON jobs(lock_at);
CREATE INDEX idx_jobs_fetch ON jobs(job_type, status, run_at, priority, id);
CREATE UNIQUE INDEX idx_jobs_idempotency_key ON jobs(job_type, idempotency_key);
