# SQLite Chat & Supabase Migration Guide

This project demonstrates a simple chat application in Rust backed by a local SQLite file (`chat.db`), with an architecture ready for migration to **Supabase** (PostgreSQL).

## Usage

1. **Initialize the Database:**
   ```sh
   cargo run --manifest-path rust/sqlite_chat/Cargo.toml -- init
   ```

2. **Send a Message:**
   ```sh
   cargo run --manifest-path rust/sqlite_chat/Cargo.toml -- send --sender Alice --message "Hello world!"
   ```

3. **List Messages:**
   ```sh
   cargo run --manifest-path rust/sqlite_chat/Cargo.toml -- list
   ```

---

## GUI

```sh
cargo run --manifest-path rust/sqlite_chat/Cargo.toml --bin sqlite_chat_gui

# Optional: start connected to a specific shared DB file
cargo run --manifest-path rust/sqlite_chat/Cargo.toml --bin sqlite_chat_gui -- shared-chat.db
```

The GUI lets you type a username, pick a room from the room list, or
type a new room name and press **Enter / create** — entering a room
creates it if it does not exist yet. The message pane shows your
messages and everyone else's in the selected (current) room only, in
a scrollable area that fills the rest of the window (pinned to the
newest message at the bottom), and refreshes about once per second,
so other local clients sharing the same SQLite file appear without
restarting. There is no security around usernames or rooms: any
name can be typed, changed, or entered by anyone with
access to the DB file.

The CLI also accepts an optional `--room` on `send` and `list`
(default: `general`), for example:

```sh
cargo run --manifest-path rust/sqlite_chat/Cargo.toml -- send --sender Alice --room random --message "Hello room!"
cargo run --manifest-path rust/sqlite_chat/Cargo.toml -- list --room random
```

Existing pre-room databases are migrated automatically: their
messages are assigned to the `general` room.

## Migrating from Local SQLite to Supabase (PostgreSQL)

Supabase is built on **PostgreSQL**, offering robust cloud scaling, authentication, row-level security (RLS), and real-time subscriptions. When transitioning from local SQLite files to Supabase, several architectural features and differences must be accounted for:

### 1. Connection & ORM Adaptation
- **SQLite (Local):** Uses file-based connections (`rusqlite`, `sqlite://chat.db`). Ideal for local offline testing, single-node apps, or embedded storage without network overhead.
- **Supabase (Cloud PostgreSQL):** Uses TCP/TLS network connections (via `pg`, `sqlx-postgres`, or Diesel/SeaORM Postgres drivers) with connection pooling (e.g. PgBouncer).
- **ORM Choice:** Using an ORM like **SeaORM** or **Diesel** allows swapping the database backend from SQLite to PostgreSQL by changing connection strings and minor dialect configurations rather than rewriting domain logic.

### 2. Real-Time Subscriptions & WebSockets
- **SQLite (Local):** Local file polling or manual query refreshes are needed to see new messages inserted by other local clients sharing the file.
- **Supabase (Cloud):** Supabase provides built-in **Realtime** via WebSockets (`postgres_changes`), allowing clients to instantly receive push notifications when a new row is inserted into the `messages` table without polling.

### 3. Authentication & Row Level Security (RLS)
- **SQLite (Local):** No built-in user authentication or authorization; any process with filesystem access to `chat.db` can read/write everything.
- **Supabase (Cloud):** Provides managed Auth (JWT tokens, OAuth, email/password) and **Row Level Security (RLS)** policies directly in PostgreSQL to restrict who can read or write specific rows (e.g., users can only send messages under their own authenticated user ID).

### 4. Data Types & UUIDs
- **SQLite:** Often stores UUIDs and Timestamps as `TEXT` strings.
- **PostgreSQL / Supabase:** Supports native `UUID` and `TIMESTAMPTZ` data types with optimized indexing.
