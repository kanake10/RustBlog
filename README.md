# RustBlog

A small blog REST API written in Rust while learning the language. It supports user accounts, posts and comments, and uses session cookies for authentication.

## Tech stack

- **[Axum](https://github.com/tokio-rs/axum)**: HTTP routing and middleware
- **[Tokio](https://tokio.rs)**: async runtime
- **[SQLx](https://github.com/launchbadge/sqlx)**: PostgreSQL access and migrations
- **[Serde](https://serde.rs)**: JSON (de)serialization
- **Argon2**: password hashing. Session tokens are stored as SHA-256 hashes.

## Getting started

### Prerequisites

- Rust (edition 2024, so 1.85 or newer)
- PostgreSQL

### Setup

1. Create a database and a `.env` file in the project root:

   ```env
   DATABASE_URL=postgres://user:password@localhost:5432/rust_blog
   # Optional: set to true to add the Secure flag to cookies (use behind HTTPS)
   COOKIE_SECURE=false
   ```

2. Run the server:

   ```sh
   cargo run
   ```

   Migrations in `migrations/` run automatically on startup. The server listens on `http://127.0.0.1:3000`.

## API

🔒 = needs a valid `session` cookie (set by `/api/auth/login`).

| Method | Path | Description |
| --- | --- | --- |
| GET | `/health` | Health check |
| POST | `/api/auth/register` | Register (`username`, `password`, optional `email`) |
| POST | `/api/auth/login` | Log in (`identifier`, `password`) and set the session cookie |
| GET 🔒 | `/api/auth/me` | Current user |
| POST 🔒 | `/api/auth/logout` | End the current session |
| POST 🔒 | `/api/auth/logout-all` | End all of the user's sessions |
| GET | `/api/posts` | List posts |
| GET | `/api/posts/{id}` | Get a post |
| POST 🔒 | `/api/posts` | Create a post (`title`, `content`) |
| PATCH 🔒 | `/api/posts/{id}` | Update a post (`title`, `content`, `published`) |
| DELETE 🔒 | `/api/posts/{id}` | Delete a post |
| GET | `/api/posts/{id}/comments` | List a post's comments |
| POST 🔒 | `/api/posts/{id}/comments` | Add a comment (`content`) |
| GET | `/api/comments/{id}` | Get a comment |
| PATCH 🔒 | `/api/comments/{id}` | Update a comment |
| DELETE 🔒 | `/api/comments/{id}` | Delete a comment |

### Example

```sh
curl -X POST http://127.0.0.1:3000/api/auth/register \
  -H 'Content-Type: application/json' \
  -d '{"username":"alice","password":"supersecret"}'

curl -c cookies.txt -X POST http://127.0.0.1:3000/api/auth/login \
  -H 'Content-Type: application/json' \
  -d '{"identifier":"alice","password":"supersecret"}'

curl -b cookies.txt -X POST http://127.0.0.1:3000/api/posts \
  -H 'Content-Type: application/json' \
  -d '{"title":"Hello","content":"My first post"}'
```

Sessions last 7 days. The cookie is `HttpOnly` and `SameSite=Strict`.

## Project structure

```
src/
├── main.rs          # Entry point: loads config, runs migrations, starts the server
├── db.rs            # Postgres connection pool
├── state.rs         # Shared application state
├── models/          # Data types: users, posts, comments
├── routes/          # HTTP handlers and the auth middleware
├── services/        # Business logic for auth and comments
└── utils/           # Password hashing helpers
migrations/          # SQL schema migrations
```
