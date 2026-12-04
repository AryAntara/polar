-- Remove the username column now that email is the sole login identifier.
ALTER TABLE users DROP INDEX username;
ALTER TABLE users DROP COLUMN username;
