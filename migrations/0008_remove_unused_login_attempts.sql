-- The former username lockout limiter was removed because it allowed account-lockout denial of service.
-- Keep migration history immutable and remove its now-unused storage in a forward migration.
DROP TABLE IF EXISTS auth_login_attempts;
