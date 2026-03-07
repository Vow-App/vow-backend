# CI Debug - Problèmes Identifiés et Solutions

## 🚨 **Problèmes Critiques Identifiés**

### 1. **Mots-clés Rust comme noms de champs**

**Fichiers affectés :**
- `crates/common/src/graphql/types/matching.rs:136:9`
- `crates/common/src/graphql/types/matching.rs:393:13` 
- `crates/common/src/graphql/types/common.rs:184:9`

**Problème :**
```rust
pub match: Option<GraphQLMatch>,  // ❌ 'match' est un mot-clé Rust
pub type: String,                 // ❌ 'type' est un mot-clé Rust
```

**Solution :**
```rust
pub match_field: Option<GraphQLMatch>,  // ✅ Renommé
pub type_field: String,               // ✅ Renommé
```

### 2. **Macros SQLx mal formatés**

**Fichiers affectés :**
- `crates/common/src/repositories/matching_repository.rs:262:21`
- `crates/common/src/graphql/dataloaders/mod.rs` (lignes 23, 54, 85, 105, 133, 159, 189, 205)

**Problème :**
```rust
let stats = sqlx::query!(r#"
             SELECT
                 COUNT(*) as total_matches,
             user_id
         )
// ❌ Problème de formatage de chaîne brute
```

**Solution :**
```rust
let stats = sqlx::query!(
    "SELECT COUNT(*) as total_matches, user_id"
    // ✅ Chaîne simple ou formatage correct
)
```

### 3. **Problème SQLx DATABASE_URL**

**Erreur :**
```
error: set `DATABASE_URL` to use query macros online, or run `cargo sqlx prepare`
```

**Solution :**
```bash
export DATABASE_URL="postgresql://postgres:postgres@localhost:5432/vow"
cargo sqlx prepare
```

## 🔧 **Plan de Correction Immédiat**

### Étape 1: Corriger les mots-clés Rust
```bash
# Dans matching.rs
sed -i 's/pub match:/pub match_field:/g' crates/common/src/graphql/types/matching.rs
sed -i 's/match:/match_field:/g' crates/common/src/graphql/types/matching.rs

# Dans common.rs  
sed -i 's/pub type:/pub type_field:/g' crates/common/src/graphql/types/common.rs
sed -i 's/type:/type_field:/g' crates/common/src/graphql/types/common.rs
```

### Étape 2: Corriger les macros SQLx
```bash
# Remplacer les chaînes brutes par des chaînes simples
# Ou utiliser le formatage correct avec sqlx::query!
```

### Étape 3: Préparer SQLx
```bash
export DATABASE_URL="postgresql://postgres:postgres@localhost:5432/vow"
cargo sqlx prepare
```

## 🎯 **Tests de Validation**

### Test 1: Compilation de base
```bash
cargo check --all-targets --all-features
```

### Test 2: Tests unitaires
```bash
cargo test --all --lib
```

### Test 3: CI local
```bash
# Installer act pour tester localement
curl -s https://raw.githubusercontent.com/nektos/act/master/install.sh | bash
act -j basic_checks
```

## 📋 **Checklist de Correction**

- [ ] Corriger les mots-clés Rust dans les types GraphQL
- [ ] Corriger le formatage des macros SQLx
- [ ] Configurer DATABASE_URL pour SQLx
- [ ] Exécuter `cargo sqlx prepare`
- [ ] Valider la compilation
- [ ] Tester le CI localement
- [ ] Pousser les corrections

## 🚀 **Commandes de Correction Rapide**

```bash
# Correction immédiate des mots-clés
find crates/common/src/graphql/types -name "*.rs" -exec sed -i 's/\bmatch\b:/match_field:/g' {} \;
find crates/common/src/graphql/types -name "*.rs" -exec sed -i 's/\btype\b:/type_field:/g' {} \;

# Préparation SQLx
export DATABASE_URL="postgresql://postgres:postgres@localhost:5432/vow"
cargo sqlx prepare

# Test final
cargo check --all-targets --all-features
```

Une fois ces corrections appliquées, le CI devrait être **vert** ! 🟢
