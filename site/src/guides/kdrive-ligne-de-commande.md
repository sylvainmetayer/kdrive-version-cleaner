---
ordre: 4
title: "kDrive en ligne de commande : rclone, WebDAV, kdvc"
h1: kDrive en ligne de commande
court: Ligne de commande
description: "Utiliser kDrive depuis un terminal Linux, macOS ou Windows : copier et synchroniser avec rclone, WebDAV selon l'offre, et nettoyer les versions avec kdvc."
chapo: "Pour copier des fichiers, prenez rclone. Pour nettoyer les anciennes versions qu'il laisse derrière lui, prenez kdvc."
resume: rclone pour copier, WebDAV en dépannage, kdvc pour les versions.
maj: 2026-12-27
---
L'application kDrive d'Infomaniak s'utilise avec une interface graphique. Sous Linux, elle est [prise en charge sur Ubuntu avec GNOME ou KDE](https://www.infomaniak.com/fr/support/faq/617). Son aide ne décrit pas d'usage sur un serveur sans écran. Voici quoi utiliser à la place.

| Besoin | Outil |
|---|---|
| Copier, envoyer, sauvegarder des fichiers | rclone |
| Ouvrir le drive comme un dossier réseau | WebDAV, selon l'offre |
| Voir et supprimer les anciennes versions | kdvc |

## Copier des fichiers avec rclone

[rclone](https://rclone.org/kdrive/) est un outil libre pour copier des fichiers vers un service en ligne. Il connaît kDrive depuis la version 1.76, sortie en novembre 2026. Vérifiez la vôtre avec `rclone version` : celle de votre distribution est peut-être plus ancienne.

Lancez la configuration et choisissez **Infomaniak kDrive** :

```sh
rclone config
```

rclone demande l'identifiant du drive. C'est le nombre placé après `/drive/` dans l'adresse de la page, quand vous ouvrez un dossier de kDrive dans le navigateur. Il ouvre ensuite une page Infomaniak pour autoriser l'accès. Sur un serveur sans navigateur, répondez « non » à cette question et suivez les instructions.

Si vous avez nommé la connexion `kdrive` :

```sh
rclone lsd kdrive:
rclone copy ~/Documents kdrive:Documents --dry-run
rclone copy ~/Documents kdrive:Documents
```

La première commande liste les dossiers. La deuxième montre ce qui serait copié, sans rien envoyer. La troisième copie.

`rclone copy` ne supprime rien à l'arrivée. `rclone sync`, lui, supprime du drive ce qui n'existe plus sur votre machine : essayez-le toujours avec `--dry-run` d'abord.

## Pourquoi l'espace se remplit après des sauvegardes

Quand rclone remplace un fichier, kDrive garde l'ancien contenu comme une version. [La documentation de rclone](https://rclone.org/kdrive/) prévient : ces versions comptent dans l'espace du drive, et remplacer souvent de gros fichiers le remplit. Une archive de 2 Go envoyée chaque nuit sous le même nom peut donc occuper jusqu'à 60 Go au bout d'un mois.

Sur l'offre gratuite my kSuite, Infomaniak indique au contraire que les versions ne comptent pas. Le guide [libérer de l'espace](/liberer-espace-kdrive/) détaille ce point.

## Nettoyer les versions avec kdvc

[kdvc](/) affiche dans le terminal le poids des anciennes versions, par dossier et par fichier. Vous choisissez une règle, par exemple garder les cinq dernières, puis vous validez après un aperçu.

```sh
kdvc --drive "Mon kDrive" --rescan
```

kdvc s'utilise au clavier, en plein écran. Il ne se lance pas en tâche planifiée, car chaque suppression demande votre accord. Les étapes sont dans [supprimer les anciennes versions](/supprimer-anciennes-versions-kdrive/), et l'installation dans [installer kdvc](/installer-kdvc/).

## Et WebDAV ?

kDrive accepte aussi WebDAV, à l'adresse `https://IDkDrive.connect.kdrive.infomaniak.com`, où `IDkDrive` est l'identifiant du drive. Il faut un mot de passe d'application. Infomaniak le réserve à [des usages ponctuels](https://www.infomaniak.com/fr/support/faq/2894), et il n'est pas disponible avec my kSuite, my kSuite+, kSuite Free et kSuite Standard.

Pour des copies régulières, préférez la connexion kDrive de rclone.
