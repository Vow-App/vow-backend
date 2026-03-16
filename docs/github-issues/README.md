# Issues GitHub — Roadmap VOW Backend

Ce dossier contient les **descriptions d’issues** (parents = Epics, enfants = sous-tâches) pour le dépôt [Vow-App/vow-backend](https://github.com/Vow-App/vow-backend), à partir de la roadmap `VOW-BACKEND-ROADMAP-APPLICATION-RENCONTRE-100-OPERATIONNEL.md`.

## Architecture parents / enfants (Option A)

Les tickets sont organisés en **Epics (parents)** et **sous-tâches (enfants)** :

- Chaque **Epic** est une issue parente qui décrit un objectif et liste ses sous-tâches (tableau avec liens vers les issues #9–#17).
- Chaque **ticket enfant** a en tête de sa description : **Epic:** #XX (lien vers l’issue parent).
- Les **Relationships** (section « Parent » / « Sub-issues » dans la barre latérale GitHub) sont renseignées via l’API [Sub-issues](https://docs.github.com/en/rest/issues/sub-issues) : les issues #9–#17 sont liées comme sub-issues de leurs Epics #18–#22.

Cela permet aux devs de voir le périmètre d’une Epic, de remonter au parent depuis une issue, et d’utiliser la vue hiérarchique / filtres par parent dans GitHub.

---

## Tickets parents (Epics)

| Issue | Titre | Enfants |
|-------|--------|---------|
| **#18** | [Epic] MVP Produit — Discovery & Matching (P0) | #9, #10 |
| **#19** | [Epic] Expérience — Temps réel & Notifications (P1) | #11, #12 |
| **#20** | [Epic] Sécurité & Confiance — Modération (P1) | #13 |
| **#21** | [Epic] Monétisation & Abonnements (P2) | #14, #17 |
| **#22** | [Epic] Complétude API — Préférences & Blocage (P2) | #15, #16 |

Les contenus des Epics sont dans `parents/` :  
`EPIC-01-mvp-discovery-matching.md`, … `EPIC-05-completude-api.md`.

---

## Tickets enfants (sous-tâches)

| Issue | Fichier | Titre | Epic |
|-------|---------|--------|------|
| #9  | `01-P0-discovery-feed.md` | Discovery feed — Query candidats deck (swipe) | #18 |
| #10 | `02-P0-mutual-match.md` | Création automatique du match (like mutuel) | #18 |
| #11 | `03-P1-websocket-messaging.md` | Messagerie temps réel (WebSocket) | #19 |
| #12 | `04-P1-notifications.md` | Notifications (stockage + API + push) | #19 |
| #13 | `05-P1-moderation.md` | Modération (reports, traitement, sanctions) | #20 |
| #14 | `06-P2-payments-stripe.md` | Paiements Stripe (webhook + checkout) | #21 |
| #15 | `07-P2-discovery-filters-api.md` | API Discovery filters (préférences deck) | #22 |
| #16 | `08-P2-block-unblock-api.md` | API Block / Unblock | #22 |
| #17 | `09-P2-quotas-likes.md` | Quotas (daily_quotas appliqués aux likes) | #21 |

---

## Création des issues (première fois)

1. **Se connecter à GitHub**  
   ```bash
   gh auth login
   ```

2. **Créer les labels** (une seule fois) :
   ```bash
   gh label create "P0" --color "B60205" --description "Priorité critique"
   gh label create "P1" --color "D93F0B" --description "Priorité haute"
   gh label create "P2" --color "FBCA04" --description "Priorité normale"
   gh label create "backend" --color "1D76DB" --description "Backend / API"
   gh label create "epic" --color "5319E7" --description "Epic / ticket parent"
   ```

3. **Créer les tickets enfants** (depuis la racine du repo) :
   ```powershell
   .\scripts\create_github_issues.ps1
   ```

4. **Créer les Epics et lier les enfants** :
   ```powershell
   .\scripts\create_epics_and_link_children.ps1
   ```
   Ce script crée les 5 issues Epic (#18–#22) et ajoute en tête de chaque issue #9–#17 la ligne **Epic:** #XX.

5. **Renseigner les Relationships (Parent / Sub-issues) sur GitHub** :  
   Pour que la section « Relationships » de la barre latérale affiche le parent et les sub-issues, exécuter (une fois les Epics et enfants créés) :
   ```powershell
   .\scripts\link_subissues_to_epics.ps1
   ```
   Ce script appelle l’API Sub-issues pour lier chaque issue #9–#17 à son Epic #18–#22.

---

## Format des fichiers

Chaque fichier enfant `.md` contient un **frontmatter** puis le corps :

```yaml
---
title: "[P0] Titre de l'issue"
labels: "priority:P0,epic:discovery,backend"
epic: "#18"
---

**Epic:** #18 [Epic] MVP Produit — Discovery & Matching (P0)

## Contexte
...
```

Les fichiers dans `parents/` ont le même principe (frontmatter `title`, `labels`) et un corps avec objectif, périmètre (tableau des sous-tâches avec #9, #10, …), critères de succès et référence roadmap.
