# 🦀 Rust Rocket API Demo

[![Render deploy](https://img.shields.io/badge/Render-46E3B7?style=for-the-badge&logo=render&logoColor=white)](https://api-frameworks-icl4.onrender.com)

A learning project built in **Rust** with the [Rocket](https://rocket.rs/) web framework.

The API is intentionally simple: its goal is not to solve a full business case, but to explore how to structure a Rocket application with layered responsibilities and manual dependency inversion through traits.

## Goals

- Try Rocket as a Rust web framework.
- Practice a layered structure: domain, application, and infrastructure.
- Use traits to decouple services, controllers, and repositories.
- Validate input through value objects that return Rust `Result` values.
- Keep persistence in memory to focus on architecture and request/response flow.

## Endpoints

| Method | Path | Success | Description |
| --- | --- | --- | --- |
| `GET` | `/` | `200 OK` | Returns all users. |
| `GET` | `/<id>` | `200 OK` | Returns one user by position-based id. |
| `GET` | `/user/<username-or-email>` | `200 OK` | Returns one user by username or email. |
| `POST` | `/` | `201 Created` | Creates a user from a JSON request body. |

Error responses:

| Status | When |
| --- | --- |
| `400 Bad Request` | Invalid username/email input, or search value not found. |
| `404 Not Found` | User id does not exist. |

## Request Format

`POST /`

```json
{
  "username": "jose",
  "password": "secret",
  "email": "jose@example.com"
}
```

## Response Format

User responses do not expose the password.

```json
{
  "username": "jose",
  "email": "jose@example.com"
}
```

List responses return an array of users.

```json
[
  {
    "username": "jose",
    "email": "jose@example.com"
  }
]
```

## Examples

Run the API:

```bash
make local
```

Create a user:

```bash
curl -i -X POST http://localhost:8000/ \
  -H "Content-Type: application/json" \
  -d '{"username":"jose","password":"secret","email":"jose@example.com"}'
```

List users:

```bash
curl -i http://localhost:8000/
```

Find a user by id:

```bash
curl -i http://localhost:8000/1
```

Find a user by username:

```bash
curl -i http://localhost:8000/user/jose
```

Find a user by email:

```bash
curl -i http://localhost:8000/user/jose@example.com
```

## Tests

```bash
make test
```

## Note

This repository is a technical demo. It uses in-memory persistence, so created users are kept only while the process is running.
