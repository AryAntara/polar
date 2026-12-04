-- apalis-mysql 1.1 compares `jobs.id` with a `JSON_TABLE`-derived column whose
-- collation follows `collation_connection` (usually utf8mb4_general_ci).
-- On servers that create new tables with a different default collation
-- (for example MariaDB 11's utf8mb4_uca1400_ai_ci), the worker fails with
-- "Illegal mix of collations". Pin the queue tables to the connection collation.
ALTER TABLE jobs DROP FOREIGN KEY jobs_ibfk_1;
ALTER TABLE jobs CONVERT TO CHARACTER SET utf8mb4 COLLATE utf8mb4_general_ci;
ALTER TABLE workers CONVERT TO CHARACTER SET utf8mb4 COLLATE utf8mb4_general_ci;
ALTER TABLE jobs ADD CONSTRAINT jobs_ibfk_1
    FOREIGN KEY (lock_by) REFERENCES workers (id) ON DELETE CASCADE;
