-- A platform administrator has no institution scope. PostgreSQL primary keys
-- imply NOT NULL, so the original composite key could not represent that role.
ALTER TABLE roles DROP CONSTRAINT IF EXISTS roles_pkey;
ALTER TABLE roles ALTER COLUMN institution_id DROP NOT NULL;
ALTER TABLE roles
    ADD CONSTRAINT roles_scope_is_valid CHECK (
        (role = 'platform_admin' AND institution_id IS NULL)
        OR (role <> 'platform_admin' AND institution_id IS NOT NULL)
    );
CREATE UNIQUE INDEX IF NOT EXISTS roles_user_role_scope_key
    ON roles (user_id, role, institution_id) NULLS NOT DISTINCT;
