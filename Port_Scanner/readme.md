# Rust Port Scanner

Un scanner de ports TCP développé en **Rust** dans le cadre d'un projet personnel d'apprentissage de la programmation et de la cybersécurité.

## Fonctionnalités

- Scan complet des ports TCP (1 à 65535).
- Scan d'une plage de ports personnalisée.
- Vérification de la validité des adresses IP.
- Vérification de la validité des numéros de ports.
- Test de connexion TCP.
- Affichage des ports détectés comme ouverts.
- Gestion des erreurs avec `Result` et `match`.

## Utilisation

### Scanner tous les ports

```bash
cargo run -- 192.168.56.30
```

### Scanner les ports de 1 jusqu'à un port donné

```bash
cargo run -- 192.168.56.30 100
```

### Scanner une plage de ports personnalisée

```bash
cargo run -- 192.168.56.30 100 200
```


Les connexions TCP sont testées avec un délai d'attente défini.

## Limites actuelles

- Scan TCP uniquement.
- Pas encore de détection automatique des services.
- Les résultats peuvent varier selon les conditions réseau et le délai d'attente configuré.

## Avertissement

Cet outil a été développé à des fins pédagogiques et pour des tests en environnement contrôlé.

Utilisez-le uniquement sur des systèmes vous appartenant ou pour lesquels vous disposez d'une autorisation explicite.

## Auteur

Projet personnel d'apprentissage de Rust et de la cybersécurité.
