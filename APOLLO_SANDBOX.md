# Apollo Sandbox - Interface Officielle de Test GraphQL

## Accès à l'interface

Ouvrez votre navigateur et accédez à :
```
http://localhost:3000/graphql
```

## 🎉 Apollo Sandbox Officiel

Cette interface utilise **Apollo Sandbox officielle** via CDN, offrant une expérience complète et professionnelle pour tester votre API GraphQL.

### Fonctionnalités Professionnelles

#### 📝 **Éditeur avancé**
- Coloration syntaxique complète
- Auto-complétion intelligente (`Ctrl+Espace`)
- Validation en temps réel
- Support des fragments et directives

#### � **Documentation interactive**
- Navigation complète du schéma
- Recherche dans les types et champs
- Exemples d'utilisation intégrés
- Documentation des types personnalisés

#### 🔧 **Outils de développement**
- **Historique** des requêtes avec recherche
- **Collections** d'opérations
- **Export** en cURL et JavaScript
- **Headers** personnalisés pour l'authentification
- **Variables** avec coloration JSON

#### 🎨 **Interface moderne**
- Thème clair/sombre automatique
- Interface responsive
- Panneaux redimensionnables
- Raccourcis clavier complets

## Requêtes Exemples

### 1. Explorer le schéma
```graphql
query {
  __schema {
    types {
      name
      kind
      description
    }
  }
}
```

### 2. Obtenir les matchs quotidiens
```graphql
query GetDailyMatches($limit: Int!) {
  dailyMatches(limit: $limit) {
    id
    firstName
    age
    city
    compatibilityScore
    photosRevealed
  }
}
```

Variables :
```json
{
  "limit": 5
}
```

### 3. Se connecter
```graphql
mutation Login($email: String!, $password: String!) {
  login(email: $email, password: $password) {
    token
    user {
      id
      email
      name
    }
  }
}
```

Variables :
```json
{
  "email": "test@example.com",
  "password": "password123"
}
```

### 4. Liker un profil (avec authentification)
```graphql
mutation LikeProfile($profileId: String!) {
  likeProfile(profileId: $profileId) {
    liked
    matched
    match {
      id
      profileId
      compatibilityScore
      createdAt
    }
  }
}
```

## 🔐 Authentification

Pour les requêtes nécessitant une authentification :

1. **Panneau Headers** (en bas à gauche)
2. **Ajoutez un header** :
   - **Key** : `Authorization`
   - **Value** : `Bearer VOTRE_TOKEN_JWT`

**Astuce** : Utilisez d'abord la mutation `login` pour obtenir un token, puis copiez-le dans les headers.

## ⚡ Raccourcis Clavier

- `Ctrl+Enter` : Exécuter la requête
- `Ctrl+Espace` : Auto-complétion
- `Ctrl+K` : Recherche dans la documentation
- `Ctrl+Shift+F` : Formater la requête
- `Ctrl+/` : Commenter/décommenter

## 🎯 Fonctionnalités Avancées

### **Collections d'opérations**
- Sauvegardez vos requêtes favorites
- Organisez-les par dossiers
- Partagez-les avec l'équipe

### **Schema Diff**
- Comparez les versions de schéma
- Visualisez les changements breaking
- Planifiez les migrations

### **Performance Insights**
- Temps de réponse des requêtes
- Analyse des complexités
- Optimisations suggérées

## 🚀 Dépannage

### Problème : "Sandbox ne charge pas"
- Vérifiez la connexion internet (nécessite CDN)
- Patientez 10-15 secondes pour le chargement initial
- Rafraîchissez la page si nécessaire

### Problème : "Connection refused"
- Vérifiez que le backend tourne : `cargo run --bin api`
- Vérifiez le port : `http://localhost:3000/health`

### Problème : "Schema not loaded"
- Patientez quelques secondes après le démarrage du backend
- Cliquez sur le bouton "Refresh Schema" dans Sandbox

### Problème : "Authentication required"
- Exécutez d'abord la mutation `login`
- Ajoutez le header `Authorization: Bearer TOKEN`
- Vérifiez que le token est valide

## 🔗 Liens Utiles

- [Apollo Sandbox Documentation Officielle](https://www.apollographql.com/docs/graphos/platform/sandbox/)
- [Apollo Studio](https://studio.apollographql.com/sandbox/)
- [Package npm @apollo/sandbox](https://www.npmjs.com/package/@apollo/sandbox)
- [API VOW Documentation](./README_GRAPHQL.md)

---

**💡 Astuce** : Apollo Sandbox fonctionne hors ligne une fois chargé et ne nécessite pas de compte Apollo pour l'utilisation locale !
