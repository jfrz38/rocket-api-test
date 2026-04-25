# 🦀 Rust Rocket API Demo

[![Render deploy](https://img.shields.io/badge/Render-46E3B7?style=for-the-badge&logo=render&logoColor=white)](https://api-frameworks-icl4.onrender.com)

A learning project built in **Rust** with the [Rocket](https://rocket.rs/) web framework.

The API is intentionally simple: its goal is not to solve a full business case, but to explore how to structure a Rocket application with layered responsibilities and manual dependency inversion through traits.

## Goals

- Try Rocket as a Rust web framework.
- Practice a layered structure: domain, application, and infrastructure.
- Use traits to decouple services, controllers, and repositories.
- Keep persistence as a stub implementation to focus on the architecture.

## Endpoints

| Method | Path | Description |
| --- | --- | --- |
| `GET` | `/` | Returns a test response from the user repository. |
| `GET` | `/<id>` | Returns a test response for a user by id. |
| `GET` | `/user/<username>` | Returns a test user from the username/email input. |
| `POST` | `/` | Receives a user as JSON and returns its email. |

Example body for `POST /`:

```json
{
  "username": "jose",
  "password": "secret",
  "email": "jose@example.com"
}
```

## Run

```bash
make local
```

## Tests

```bash
make test
```

## Note

This repository is a technical demo. It does not include a real database or external persistence; the current repositories are stubs used to demonstrate the flow between layers.
