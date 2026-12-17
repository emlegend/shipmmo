# WebSocket Protocol Documentation

## Authentication (Planned for Phase 7)

WebSocket connections (to be added at `/ws` in Phase 7) will authenticate using the session token obtained from `POST /auth/login`.

- Clients will present the session token during the WebSocket handshake (for example via `Authorization: Bearer <token>` or a query parameter, to be finalized in P068).
- Unauthenticated, invalid, or expired tokens will be rejected before entering the world simulation.
