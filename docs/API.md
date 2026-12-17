# HTTP API Documentation

## Authentication

Protected endpoints require a Bearer session token in the `Authorization` header:

```text
Authorization: Bearer <token>
```

### Register User

- **Method & Path:** `POST /auth/register`
- **Auth required:** No
- **Request Body:**

```json
{
  "email": "captain@example.com",
  "password": "correct-horse-battery-staple"
}
```

- **Responses:**
  - `201 Created`: User created.
    ```json
    {
      "id": "550e8400-e29b-41d4-a716-446655440000",
      "email": "captain@example.com"
    }
    ```
  - `400 Bad Request`: Invalid email, password shorter than 8 characters, or email already registered.

### Login

- **Method & Path:** `POST /auth/login`
- **Auth required:** No
- **Request Body:**

```json
{
  "email": "captain@example.com",
  "password": "correct-horse-battery-staple"
}
```

- **Responses:**
  - `200 OK`: Session created (valid for 7 days).
    ```json
    {
      "token": "9b1deb4d-3b7d-4bad-9bdd-2b0d7b3dcb6d",
      "expires_at": "2026-12-24T12:00:00Z"
    }
    ```
  - `401 Unauthorized`: Invalid email or password.

### Current Authenticated User

- **Method & Path:** `GET /auth/me`
- **Auth required:** Yes (`Authorization: Bearer <token>`)
- **Responses:**
  - `200 OK`:
    ```json
    {
      "user_id": "550e8400-e29b-41d4-a716-446655440000"
    }
    ```
  - `401 Unauthorized`: Missing, invalid, or expired token.

### Logout

- **Method & Path:** `POST /auth/logout`
- **Auth required:** Yes (`Authorization: Bearer <token>`)
- **Responses:**
  - `204 No Content`: Session invalidated.
  - `401 Unauthorized`: Missing, invalid, or expired token.

## Players

### Get Current Player Profile

- **Method & Path:** `GET /players/me`
- **Auth required:** Yes (`Authorization: Bearer <token>`)
- **Responses:**
  - `200 OK`:
    ```json
    {
      "id": "550e8400-e29b-41d4-a716-446655440001",
      "user_id": "550e8400-e29b-41d4-a716-446655440000",
      "name": "Captain",
      "created_at": "2026-12-17T12:00:00Z"
    }
    ```
  - `401 Unauthorized`: Missing, invalid, or expired token.
  - `404 Not Found`: Player profile not found.

## Ships

### Create Ship

- **Method & Path:** `POST /ships`
- **Auth required:** Yes (`Authorization: Bearer <token>`)
- **Request Body:**

```json
{
  "name": "Black Pearl",
  "ship_type": "sloop"
}
```

- **Responses:**
  - `201 Created`: Returns the created ship object with default position/velocity/rotation (`0.0`).
  - `400 Bad Request`: Empty ship name.
  - `401 Unauthorized`: Missing, invalid, or expired token.
  - `404 Not Found`: Player profile not found.

### List Owned Ships

- **Method & Path:** `GET /ships`
- **Auth required:** Yes (`Authorization: Bearer <token>`)
- **Responses:**
  - `200 OK`: JSON array of ships owned by the authenticated player.
  - `401 Unauthorized`: Missing, invalid, or expired token.

### Get Ship Detail

- **Method & Path:** `GET /ships/:id`
- **Auth required:** Yes (`Authorization: Bearer <token>`)
- **Responses:**
  - `200 OK`: Ship object.
  - `401 Unauthorized`: Missing, invalid, or expired token.
  - `403 Forbidden`: Ship is owned by another player.
  - `404 Not Found`: Ship not found.

### Update Ship

- **Method & Path:** `PATCH /ships/:id`
- **Auth required:** Yes (`Authorization: Bearer <token>`)
- **Request Body:**

```json
{
  "name": "Flying Dutchman",
  "ship_type": "galleon"
}
```

- **Responses:**
  - `200 OK`: Updated ship object.
  - `400 Bad Request`: Empty ship name.
  - `401 Unauthorized`: Missing, invalid, or expired token.
  - `403 Forbidden`: Ship is owned by another player.
  - `404 Not Found`: Ship not found.
