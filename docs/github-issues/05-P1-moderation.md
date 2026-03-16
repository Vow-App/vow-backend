---
title: "[P1] Modération (reports, traitement, sanctions)"
labels: "priority:P1,epic:moderation,backend"
epic: "#20"
---

**Epic:** #20 [Epic] Sécurité & Confiance — Modération (P1)

## Contexte

Le block est géré (action_type block + is_blocked). Le report existe (action_type report) mais il n’y a pas de workflow : liste des reports, traitement par un modérateur, sanctions (blocage, suspension).

## User story

**En tant qu’** administrateur / modérateur,  
**je veux** lister les reports, les traiter (accepter/rejeter) et voir une sanction appliquée au compte rapporté en cas d’acceptation,  
**afin de** maintenir la confiance et la sécurité sur la plateforme.

## Règles métier

- Les reports sont soit des **actions** (type report + metadata : reason, reported_user_id), soit une table dédiée `reports` (reporter_id, reported_id, reason, status, reviewed_at, reviewer_id).
- **API modération** (réservée admin/modérateur) : liste des reports (filtrés par statut), détail, mutation « traiter » (accept/reject). En cas d’acceptation : appliquer une sanction (blocage du compte rapporté, ou incrément d’un compteur de reports acceptés).
- **Règle** : après X reports acceptés (ou gravité), désactiver le compte (account_status = banned ou is_suspended) et exposer cela dans l’API (AppError::Blocked ou champ user).

## Spécification technique

| Élément | Détail |
|--------|--------|
| **Option A** | Réutiliser `vow.actions` avec action_type = report et metadata ; vue ou requête « reports » filtrant par type report. |
| **Option B** | Table `vow.reports` (id, reporter_id, reported_id, reason, status enum, reviewed_at, reviewer_id, created_at). Migration + repo + service. |
| **API** | Query `reports(status?)` (protégée par rôle admin/modérateur), mutation `resolveReport(id, accept: Boolean)` qui met à jour le statut et applique la sanction si accept. |
| **Intégration** | Dans UserService ou au chargement user, vérifier account_status / is_suspended ; retourner Blocked ou champ approprié si le compte est banni. |

## Livrables (checklist)

- [ ] Schéma reports (table ou usage explicite de actions + metadata).
- [ ] Endpoints ou resolvers modération : list reports, resolve report.
- [ ] Règles de sanction (ex. après N reports acceptés → ban) et intégration avec account_status / is_suspended.
- [ ] Tests et documentation.

## Critères d’acceptation

- [ ] Un modérateur peut lister les reports et les marquer comme acceptés ou rejetés.
- [ ] Lorsqu’un report est accepté, une sanction configurable est appliquée (ex. blocage du compte rapporté).
- [ ] L’utilisateur sanctionné reçoit une erreur appropriée (Blocked / compte suspendu) dans l’API.

## Références

- Roadmap : § 5.5
- Dépendance : définition du rôle « modérateur » (champ user ou table rôles) et vérification du rôle dans les resolvers.
