# Database Migrations

This directory contains SQLx migration files for the ship-mmo-backend project.

## Migration format

Each migration is a numbered SQL file with `-- Up` and `-- Down` markers:

```sql
-- Up
CREATE TABLE example (
    id INTEGER PRIMARY KEY
);

-- Down
DROP TABLE example;
```

SQLx applies the `-- Up` section when migrating forward and the `-- Down` section when rolling back.

## Migration order

Migration files are applied in lexical order by filename prefix.

Current migrations:

| File | Task | Description |
| --- | --- | --- |
| `001_init.sql` | P015 | Initial migration skeleton |

## How to run

```bash
# Apply migrations to a database
sqlx migrate run --database-url "postgres://user:password@host:port/db"

# Roll back the most recent migration
sqlx migrate revert --database-url "postgres://user:password@host:port/db"
```

Alternatively, migrations can be embedded into the binary at compile time using `sqlx::migrate!()`.