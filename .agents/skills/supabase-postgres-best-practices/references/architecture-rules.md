# Supabase Postgres, Row-Level Security (RLS) & Edge Functions — Extended Rules (`supabase-postgres-best-practices`)

Design high-speed RLS policies with indexed auth.uid() subqueries, connection pooling, and type-safe Supabase clients. Official verified blueprint for Cursor, Claude Code, OpenCode, Codex, and Windsurf.

```sql
SET lock_timeout = '2000ms';
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_supabase_cursor
  ON public.records (tenant_id, created_at DESC, id DESC)
  WHERE deleted_at IS NULL;
```
