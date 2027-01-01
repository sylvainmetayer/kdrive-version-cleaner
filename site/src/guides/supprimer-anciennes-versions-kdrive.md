---
ordre: 2
title: "Supprimer les anciennes versions de fichiers sur kDrive"
h1: Supprimer les anciennes versions sur kDrive
court: Supprimer les versions
description: "Supprimer l'historique des versions sur kDrive : fichier par fichier dans l'interface web, ou par dossier et par règle avec kdvc, un outil gratuit."
chapo: "Pour quelques fichiers, l'interface web suffit. Pour un dossier entier ou une règle, utilisez kdvc."
resume: L'interface web pour un fichier, kdvc pour un dossier ou une règle.
autre: /en/delete-old-versions-kdrive/
maj: 2026-12-27
---
## Depuis l'interface web, fichier par fichier

1. Sélectionnez le fichier, ouvrez le menu **⋮**, puis **Historique des versions**.
2. Supprimez une version avec son propre menu, ou toutes avec le bouton prévu.

Pour voir les versions de tous vos fichiers, passez par **Gestion du kDrive**, puis l'espace de stockage, et choisissez **Versions de fichiers**. [L'aide d'Infomaniak](https://www.infomaniak.com/fr/support/faq/2384/restaurer-un-fichier-kdrive-a-sa-version-precedente) décrit ces écrans. Elle ne mentionne pas de règle du type « garder les 5 dernières » ni de nettoyage par dossier.

## Par dossier ou par règle, avec kdvc

[kdvc](/) est un outil gratuit qui s'utilise dans un terminal et passe par l'API d'Infomaniak. Après [l'installation](/installer-kdvc/), le nettoyage se fait en quatre étapes.

1. **Choisissez une cible.** Dans l'onglet Explorateur ou Top fichiers, placez-vous sur un fichier ou un dossier et appuyez sur <kbd>c</kbd>. <kbd>C</kbd> prend tout ce qui est affiché.
2. **Choisissez une règle.** Les flèches règlent le nombre de versions ou de jours.
3. **Relisez l'aperçu.** Il liste chaque version concernée et l'espace libéré. Rien n'est supprimé à ce stade.
4. **Tapez « oui ».** Les suppressions partent une par une, et <kbd>Échap</kbd> les interrompt.

{% ecran "regle", "Fenêtre Règle de nettoyage de kdvc sur le dossier Sauvegardes : garder les 5 dernières versions, supprimer celles de plus de 90 jours, ou tout supprimer sauf la version courante.", "Le choix de la règle, sur un dossier d'exemple." %}

## Quelle règle choisir

| Règle | Quand l'utiliser |
|---|---|
| Garder les N dernières | Fichiers modifiés tous les jours : vous gardez de quoi revenir un peu en arrière. |
| Supprimer après X jours | Projets terminés, dont seul l'état récent compte. |
| Tout sauf la version courante | Fichiers sauvegardés ailleurs, quand la place presse. |
| Sélection à la main | Un fichier précis, dont vous voulez garder certaines dates. |

La règle par nombre inclut la version courante : « garder les 5 dernières » laisse le fichier actuel et quatre anciennes versions. La règle par âge regarde la date de création de la version, pas celle de son remplacement : si un fichier inchangé depuis deux ans a été écrasé hier par erreur, sa bonne version a deux ans et serait supprimée. Choisissez une durée plus courte que celle de votre offre. Sur kDrive Solo, où les versions vivent 60 jours au plus, « plus de 90 jours » ne trouve rien.

## Ce que kdvc ne supprime jamais

- La version courante de vos fichiers. Si la liste reçue ne correspond pas exactement au dernier scan, la version la plus récente est gardée par prudence.
- Les versions marquées « conserver indéfiniment » dans kDrive.
- Une version protégée entre l'aperçu et la suppression, si plus de cinq minutes les séparent : la liste est relue juste avant.

## Peut-on récupérer une version supprimée ?

Non, considérez que c'est définitif. kdvc garde un journal de ce qui a été supprimé, exportable en CSV, mais pas le contenu des versions. En cas d'hésitation, téléchargez d'abord la version depuis l'interface web, ou marquez-la « conserver indéfiniment ».

## Combien de temps cela prend

L'API d'Infomaniak accepte 60 requêtes par minute, et kdvc respecte cette limite. L'aperçu demande une requête par fichier et la suppression une par version : comptez un peu plus d'une minute pour 71 versions, et près de 17 minutes pour 1 000.

Supprimer des versions ne libère pas de place sur toutes les offres. Vérifiez la vôtre dans le guide [libérer de l'espace sur kDrive](/liberer-espace-kdrive/).
