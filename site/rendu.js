// Du terminal au HTML : captures ANSI, champ de versions du haut de page, typographie française.
const echapper = (s) => s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');

/** Capture `tmux capture-pane -e` → HTML : une classe par attribut (la CSP refuse les styles en ligne). */
export function ansi(source) {
  let etat = {};
  let html = '';
  for (const bout of source.trimEnd().split(/(\x1b\[[\d;]*m)/)) {
    const sgr = /^\x1b\[([\d;]*)m$/.exec(bout);
    if (sgr) {
      const codes = sgr[1].split(';').map(Number);
      while (codes.length) {
        const c = codes.shift();
        if (c === 0) etat = {};
        else if (c === 1 || c === 2 || c === 4) etat[c] = `s${c}`;
        else if (c === 39) delete etat.fg;
        else if (c === 49) delete etat.bg;
        else if (c === 38 || c === 48) {
          codes.shift(); // 5 : couleur indexée
          etat[c === 38 ? 'fg' : 'bg'] = `${c === 38 ? 'f' : 'b'}${codes.shift()}`;
        } else throw new Error(`code ANSI non géré : ${c}`);
      }
    } else if (bout) {
      const classes = Object.values(etat).join(' ');
      html += classes ? `<span class="${classes}">${echapper(bout)}</span>` : echapper(bout);
    }
  }
  return html;
}

const brut = (source) => source.replace(/\x1b\[[\d;]*m/g, '');

/** Fichiers de l'onglet « Top fichiers » : nom et nombre d'anciennes versions. */
export const fichiersDuTop = (source) =>
  [...brut(source).matchAll(/ \/(?:\S+\/)*(\S+) +(\d+) +[\d,]+ [KMG]o/g)].map(([, nom, n]) => ({ nom, anciennes: Number(n) }));

/** Anciennes versions de la fenêtre « Versions », de la plus récente à la plus ancienne. */
export const versionsDuFichier = (source) =>
  [...brut(source).matchAll(/\[ \] (\d{4}-\d\d-\d\d) \d\d:\d\d ([\d,]+) Go/g)].map(([, date, go]) => ({ date, go: Number(go.replace(',', '.')) }));

/** Espace libéré par « garder les n dernières versions, courante comprise ». */
export const libere = (versions, n) => ({
  nombre: versions.length - (n - 1),
  go: versions.slice(n - 1).reduce((s, v) => s + v.go, 0).toFixed(0),
});

const COLONNES = 80;
const TRAMES = [['#', 4], ['*', 4], ['+', 3], ['=', 3], ['-', 2], [':', 2]];
const span = (classe, texte) => `<tspan class="${classe}">${texte}</tspan>`;

/** Une bande par fichier : la version courante à droite, les anciennes vers la gauche, de plus en plus pâles. */
function bande({ nom, anciennes }, gardees, mot) {
  const restantes = Math.min(anciennes, gardees - 1);
  const titre = `${nom}  ${restantes} ${mot}`;
  const pas = Math.floor((COLONNES - 8) / anciennes);
  let ligne = ' '.repeat(COLONNES - 7 - anciennes * pas);
  for (let i = anciennes - 1; i >= 0; i--) {
    const [signe, ton] = i < restantes ? TRAMES[Math.floor((i / anciennes) * TRAMES.length)] : ['.', 1];
    ligne += `${span(`t${ton}`, signe.repeat(pas - 1))} `;
  }
  ligne += span('t5', '@@@@@@@');
  return [' '.repeat(COLONNES - titre.length) + span('nom', titre), ligne, ligne, ''];
}

const TEXTES_CHAMP = {
  fr: { anciennes: 'anciennes', regle: (n) => ` garder les ${n} dernières versions ` },
  en: { anciennes: 'old', regle: (n) => ` keep the last ${n} versions ` },
};

/** Dessin du haut de page, sur une grille de 8 x 16 : trois fichiers avant la règle, puis après. */
export function champ(fichiers, garder, lang = 'fr') {
  const mot = TEXTES_CHAMP[lang].anciennes;
  const regle = TEXTES_CHAMP[lang].regle(garder);
  const lignes = [
    ...fichiers.flatMap((f) => bande(f, Infinity, mot)),
    span('coupe', `${'─'.repeat(COLONNES - regle.length - 7)}${regle}───────`), '',
    ...fichiers.flatMap((f) => bande(f, garder, mot)),
  ].slice(0, -1);
  const textes = lignes.map((l, i) => (l ? `<text y="${i * 16 + 12}">${l}</text>` : '')).join('');
  return `<svg class="champ" viewBox="0 0 ${COLONNES * 8} ${lignes.length * 16}" preserveAspectRatio="xMaxYMid slice" aria-hidden="true">${textes}</svg>`;
}

/** Apostrophes courbes et espaces insécables, hors balises, code et données. */
export function typographie(html) {
  let saut = '';
  return html.split(/(<[^>]*>)/).map((bout) => {
    if (bout[0] === '<') {
      const [, fin, nom] = /^<(\/?)([a-z0-9]*)/i.exec(bout) ?? [];
      if (!saut && !fin && /^(pre|code|script)$/.test(nom)) saut = nom;
      else if (saut && fin && nom === saut) saut = '';
      return bout;
    }
    if (saut) return bout;
    return bout.replace(/my kSuite/g, 'my\u00a0kSuite').replace(/(\p{L})(?:'|&#39;)(?=[\p{L}«])/gu, '$1’').replace(/« /g, '«\u00a0').replace(/ (?=[:;?!»])/g, '\u00a0').replace(/(\d) (?=(?:Go|Mo|To|jours|versions|min)\b)/g, '$1\u00a0');
  }).join('');
}
