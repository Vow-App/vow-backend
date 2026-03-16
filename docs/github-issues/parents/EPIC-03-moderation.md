---
title: "[Epic] Sécurité & Confiance — Modération (P1)"
labels: "epic,P1,backend"
---

## Objectif de l'Epic

Mettre en place un **workflow de modération** : les reports (déjà créés via actions) sont **listés**, **traités** (accepter/rejeter) par un modérateur, et des **sanctions** (blocage, suspension) sont appliquées au compte rapporté. Essentiel pour la confiance et la sécurité de la plateforme.

## Périmètre

| Sous-tâche | Issue | Description |
|------------|-------|-------------|
| - [ ] | #13 | **[P1] Modération (reports, traitement, sanctions)** : schéma/API reports, list + resolve (accept/reject), règles de sanction (ex. ban après N reports acceptés), intégration account_status / is_suspended. |

## Critères de succès (Epic)

- Un modérateur peut lister les reports (filtrés par statut), les marquer comme acceptés ou rejetés.
- Lorsqu’un report est accepté, une sanction configurable est appliquée (ex. blocage du compte rapporté).
- L’utilisateur sanctionné reçoit une erreur appropriée (Blocked / compte suspendu) dans l’API.

## Référence

- Roadmap : `docs/VOW-BACKEND-ROADMAP-APPLICATION-RENCONTRE-100-OPERATIONNEL.md` — § 5.5 ; Phase 3 (Sécurité et revenus).
