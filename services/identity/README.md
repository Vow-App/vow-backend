# Identity Service

## Env

- `SERVICE_NAME`
- `HTTP_ADDR`
- `DATABASE_URL`
- `REDIS_URL`
- `JWT_PRIVATE_KEY`
- `JWT_ISSUER`
- `JWT_AUDIENCE`
- `ARGON2_SECRET_SALT`
- `REFRESH_TOKEN_PEPPER`

## Endpoints

- `GET /healthz`
- `GET /readyz`
- `GET /metrics`
- `POST /auth/signup`
- `POST /auth/login`
- `POST /auth/refresh`
- `POST /auth/logout`
- `GET /auth/sessions`
- `DELETE /auth/sessions/{id}`
- `GET /.well-known/jwks.json`
