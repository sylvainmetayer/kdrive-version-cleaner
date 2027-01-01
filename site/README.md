# Site de kdvc

Site statique (Eleventy 3), pour https://kdvc.sylvain.dev : un accueil et quatre guides en français, un par intention de recherche, plus un accueil et un guide en anglais (`src/en/`). Une page traduite nomme sa jumelle dans `autre`, qui donne les `hreflang`.

- Lancer : `npm install && npm start` (ou `mise run dev`). Tester : `npm test` (construit le site, puis vérifie balises, liens, données structurées et téléchargements).
- Publier : Cloudflare Pages, racine `site`, commande `npm test`, sortie `_site`. L'accès au dépôt entier est nécessaire : la version affichée et les liens de téléchargement viennent de `../Cargo.toml`.
- Textes : `src/index.njk` et `src/guides/*.md`. Apostrophes courbes et espaces insécables sont posées à la construction (`rendu.js`). Mettre `maj` à jour quand le contenu change : la date va dans la page et le sitemap.
- Captures : vraie sortie de kdvc, enregistrée par `captures/capturer.sh` contre `captures/serveur.py` (données inventées). À relancer quand l'interface change. Le dessin du haut de page et l'essai de règle en sont tirés. Puis `captures/animation.sh`, qui en refait `docs/kdvc.gif` (README du dépôt).
- Bing : `indexnow.js` annonce les pages nouvelles ou modifiées pendant le build de production.
- Images de partage : `og/images.sh`, à relancer si le `h1` d'une page change.
- Style : thème Cobalt de Hallmark, `src/assets/`. Polices sous licence OFL (Familjen Grotesk, IBM Plex Sans, JetBrains Mono), réduites au latin et aux caractères du terminal.
- Les affirmations sur kDrive (quota, durées, menus) viennent de l'aide d'Infomaniak, liée dans chaque guide. Les relire avant de les modifier.
