# WebSocket Protocol Documentation

## Endpoint & Authentication

- **URL:** `GET /ws`
- **Authentication:** Pass a valid session token from `POST /auth/login` either as:
  - `Authorization: Bearer <token>` header, or
  - `?token=<token>` query parameter.
- Missing or invalid tokens are rejected with `401 Unauthorized`.
- If the authenticated player has no ship, the upgrade is rejected with `404 Not Found`.

## Client-to-Server Messages

### Movement Input

```json
{
  "type": "input",
  "thrust": true,
  "brake": false,
  "turn_left": false,
  "turn_right": true
}
```

### Ping

```json
{
  "type": "ping"
}
```

## Server-to-Client Messages

### Welcome (sent on connect)

```json
{
  "type": "welcome",
  "ship_id": "550e8400-e29b-41d4-a716-446655440000",
  "position": { "x": 0.0, "y": 0.0 },
  "rotation": 0.0
}
```

### World State (sent at ~20 Hz, filtered to nearby ships within 2000 units)

```json
{
  "type": "world_state",
  "ships": [
    {
      "ship_id": "550e8400-e29b-41d4-a716-446655440000",
      "name": "Black Pearl",
      "ship_type": "sloop",
      "x": 12.5,
      "y": 0.0,
      "vx": 25.0,
      "vy": 0.0,
      "rotation": 0.0
    }
  ]
}
```

### Pong

```json
{
  "type": "pong"
}
```

### Error

```json
{
  "type": "error",
  "message": "invalid message format"
}
```
