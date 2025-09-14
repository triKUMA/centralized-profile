create extension if not exists pgcrypto;
create extension if not exists citext;
create extension if not exists pg_trgm;

do $$ begin
  create type visibility_level as enum('public', 'delegate', 'private');
exception when duplicate_object then null; end $$;


create table if not exists profiles (
  id uuid primary key default gen_random_uuid(),
  handle citext unique not null
    check (handle ~ '^[a-z0-9][a-z0-8._-]{2,31}$'),
  display_name text
);

create index if not exists idx_profiles_handle_trgm on profiles using gin (handle gin_trgm_ops);
create index if not exists idx_profiles_display_name_trgm on profiles using gin (display_name gin_trgm_ops);