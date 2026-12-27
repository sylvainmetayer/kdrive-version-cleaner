---
ordre: 3
title: "Installer kdvc et créer un token API kDrive"
h1: Installer kdvc et créer son token
court: Installer kdvc
description: "Installer kdvc sous Linux, macOS ou Windows, créer un token API Infomaniak avec le scope drive, puis lancer un premier scan de votre kDrive, pas à pas."
chapo: "Trois étapes : récupérer le programme, créer un token chez Infomaniak, lancer le premier scan."
resume: Linux, macOS ou Windows, avec le token API à créer chez Infomaniak.
maj: 2026-12-27
---
kdvc s'utilise dans un terminal, au clavier. Aucun compte n'est à créer, à part le token chez Infomaniak.

## Installer le programme

Téléchargez [l'archive de votre système](/#telecharger), puis suivez la partie qui vous concerne.

### Linux

```sh
tar xzf kdvc-*.tar.gz
install -D kdvc-*/kdvc ~/.local/bin/kdvc
kdvc --version
```

Sur ARM (Raspberry Pi, serveur), il faut Debian 13, Ubuntu 24.04 ou plus récent. Sur un système plus ancien, passez par `cargo install`, plus bas.

### macOS

```sh
tar xzf kdvc-*.tar.gz
xattr -d com.apple.quarantine kdvc-*/kdvc
sudo mkdir -p /usr/local/bin
sudo install kdvc-*/kdvc /usr/local/bin/kdvc
kdvc --version
```

`xattr` lève le blocage que macOS applique aux programmes téléchargés avec un navigateur et non signés auprès d'Apple. Si elle répond « No such xattr », il n'y avait rien à lever.

### Windows

Extrayez l'archive `.zip`, ouvrez un terminal dans le dossier obtenu, puis lancez `.\kdvc.exe --version`. Windows peut afficher un avertissement, car le programme n'est pas signé.

### Avec mise ou cargo

```sh
mise use -g github:sylvainmetayer/kdrive-version-cleaner
```

```sh
cargo install --locked --git https://github.com/sylvainmetayer/kdrive-version-cleaner
```

### Vérifier le fichier

Chaque archive vient avec une somme SHA-256 et une attestation de provenance, sur [la page des versions](https://github.com/sylvainmetayer/kdrive-version-cleaner/releases/latest). Avec l'outil `gh` de GitHub :

```sh
gh attestation verify kdvc-*.tar.gz --owner sylvainmetayer
```

## Créer le token API Infomaniak

1. Ouvrez [la page des tokens](https://manager.infomaniak.com/v3/ng/profile/user/token/list) dans le manager Infomaniak.
2. Créez un token avec le scope **drive**. Ajoutez **accounts** pour que kdvc trouve votre compte tout seul.
3. Copiez-le et gardez-le secret : il donne accès à vos fichiers.

Donnez-le ensuite à kdvc. Sous Linux, le plus simple est un fichier que vous seul pouvez lire :

```sh
mkdir -p ~/.config/kdvc
(umask 077; cat > ~/.config/kdvc/token)
```

Collez le token, appuyez sur <kbd>Entrée</kbd>, puis sur <kbd>Ctrl</kbd>+<kbd>D</kbd>. Sous macOS, le même fichier va dans `~/Library/Application Support/kdvc/token` (créez le dossier `kdvc` s'il manque).

Sous Windows, passez par une variable d'environnement, valable jusqu'à la fermeture du terminal :

```powershell
$env:KDRIVE_TOKEN = Read-Host "Token"
```

kdvc ne parle qu'à l'API d'Infomaniak. Le token et la liste de vos fichiers restent sur votre ordinateur.

## Lancer le premier scan

```sh
kdvc
```

kdvc propose vos drives s'il y en a plusieurs, puis lit l'arborescence. Le résultat est gardé en cache : <kbd>r</kbd> relance un scan, <kbd>?</kbd> affiche l'aide et <kbd>q</kbd> quitte. La suite est dans [supprimer les anciennes versions](/supprimer-anciennes-versions-kdrive/).

## Si kdvc ne trouve pas votre compte

Sans le scope **accounts**, indiquez le compte vous-même. Son identifiant est le nombre visible dans l'adresse du manager, juste après `/v3/` :

```sh
kdvc --account 123456
```

## Désinstaller

Supprimez le programme, puis révoquez le token dans le manager Infomaniak. Sous Linux, les données de kdvc sont dans `~/.config/kdvc`, `~/.cache/kdvc` et `~/.local/share/kdvc`. Ce dernier dossier contient le journal de vos suppressions.
