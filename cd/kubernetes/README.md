# Kubernetes deploy skeleton

This folder is a placeholder for Helm charts / manifests.

Recommended approach:

- One Deployment + Service per microservice
- One ConfigMap per service for non-secret env
- One Secret per service for secrets
- Ingress (or API gateway) in front of services
