# Docker Compose deploy skeleton

This folder is a placeholder for remote Docker Compose deployment.

Typical flow:

- Build and push images in CI
- Pull images on staging host
- Run docker compose with a staging-specific compose file
