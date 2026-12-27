---
ordre: 1
title: "Libérer de l'espace sur kDrive : 3 endroits à nettoyer"
h1: Libérer de l'espace sur kDrive
court: Libérer de l'espace
description: "kDrive plein ? Gros fichiers, corbeille, anciennes versions : où regarder dans l'interface, ce qui compte dans le stockage selon l'offre, et quoi supprimer."
chapo: "Votre kDrive est presque plein ? Regardez trois endroits : les gros fichiers, la corbeille et les anciennes versions."
resume: Gros fichiers, corbeille, anciennes versions, et ce qui compte selon l'offre.
maj: 2026-12-27
---
Tout ce qui suit se fait depuis l'interface web de kDrive, sauf le nettoyage des versions par règle, où [kdvc](/) prend le relais.

## Voir ce qui prend de la place

Dans le menu de gauche, dépliez **Gestion du kDrive**, puis ouvrez **Espace de stockage**. Un menu déroulant permet de choisir entre les fichiers volumineux et les versions de fichiers. Sélectionnez ensuite ce que vous voulez traiter, puis passez par le menu **⋮** au-dessus de la sélection.

Pour connaître le poids d'un dossier, faites un clic droit dessus. La démarche complète est dans [l'aide d'Infomaniak sur le stockage](https://www.infomaniak.com/fr/support/faq/2387/gerer-le-stockage-kdrive).

## Vider la corbeille

Un fichier supprimé part à la corbeille. Pour l'offre my kSuite, Infomaniak précise qu'il continue d'occuper de la place tant qu'il y reste.

Les fichiers y restent au moins 30 jours. Selon l'offre et le réglage choisi, cela peut aller jusqu'à un an, par exemple sur kDrive Solo, Team et Pro. Pour ne pas attendre, ouvrez **Corbeille** dans le menu de gauche, puis **Vider la corbeille**. C'est définitif : parcourez la liste avant de valider. Les durées par offre sont dans [l'aide sur la corbeille](https://www.infomaniak.com/fr/support/faq/2383).

## Nettoyer les anciennes versions

À chaque modification d'un fichier, kDrive garde la version précédente. Un fichier de 400 Mo modifié soixante fois peut donc occuper plus de 20 Go, alors que vous n'en voyez qu'un seul dans le dossier.

Ces versions s'effacent d'elles-mêmes une fois la limite de l'offre atteinte :

| Offre | Versions gardées | Durée |
|---|---|---|
| my kSuite | 30 | 30 jours |
| my kSuite+ | 60 | 120 jours |
| kDrive Solo et Team | 100 | 60 jours |
| kDrive Pro | 200 | 120 jours |
| kSuite gratuit | 30 | 30 jours |
| kSuite Standard | 100 | 120 jours |
| kSuite Business | 200 | 180 jours |
| kSuite Enterprise | 200 | 365 jours |

Limites maximales relevées en décembre 2026 dans [l'aide d'Infomaniak sur les versions](https://www.infomaniak.com/fr/support/faq/2384/restaurer-un-fichier-kdrive-a-sa-version-precedente). Une version marquée « conserver indéfiniment » reste au-delà.

Si vous manquez de place maintenant, vous pouvez les supprimer sans attendre : le guide [supprimer les anciennes versions](/supprimer-anciennes-versions-kdrive/) compare l'interface web et kdvc.

## Les versions comptent-elles dans le stockage ?

Cela dépend de l'offre, et c'est à vérifier avant de commencer.

- **my kSuite, l'offre gratuite** : non. [Infomaniak l'écrit](https://www.infomaniak.com/fr/support/faq/2487/kdrive-my-ksuite-check-used-storage-space-and-free-up-space), et supprimer les versions n'y libère pas de place. Concentrez-vous sur la corbeille et les gros fichiers.
- **Les autres offres** : l'aide générale sur le stockage indique que les versions sont comptabilisées. Elle ne détaille pas offre par offre.

En cas de doute, supprimez les versions d'un seul gros fichier et comparez l'espace utilisé avant et après.

## Dans quel ordre s'y prendre

1. Videz la corbeille, si vous êtes sûr de son contenu.
2. Supprimez les gros fichiers devenus inutiles, puis videz de nouveau la corbeille.
3. Nettoyez les anciennes versions des fichiers lourds et souvent modifiés : montages, maquettes, archives, machines virtuelles.

Pour la troisième étape, kdvc classe vos fichiers par poids de leurs anciennes versions :

{% ecran "explorateur", "Onglet Explorateur de kdvc : le dossier Sauvegardes contient 113,3 Go d'anciennes versions, Projets 64,5 Go, Documents 8,2 Go.", "Le poids des anciennes versions, dossier par dossier, sur un drive d'exemple." %}
