import { readFileSync } from 'node:fs';
import { IdAttributePlugin } from '@11ty/eleventy';
import indexnow from './indexnow.js';
import { ansi, champ, fichiersDuTop, libere, typographie, versionsDuFichier } from './rendu.js';

const capture = (nom) => readFileSync(`src/captures/${nom}.ansi`, 'utf8');
const dateLongue = (d, lang) => d.toLocaleDateString(lang === 'en' ? 'en-GB' : 'fr-FR', { day: 'numeric', month: 'long', year: 'numeric', timeZone: 'UTC' });

export default function config(eleventyConfig) {
  eleventyConfig.addPlugin(IdAttributePlugin, { selector: 'h2' });
  for (const f of ['fonts', 'assets', 'og']) eleventyConfig.addPassthroughCopy(`src/${f}`);
  for (const f of ['_headers', 'favicon.svg', 'favicon.ico', 'apple-touch-icon.png']) eleventyConfig.addPassthroughCopy({ [`src/${f}`]: f });
  eleventyConfig.addWatchTarget('src/captures/');

  // Vraie sortie de kdvc, en texte : nette à toute taille, sans image à charger.
  eleventyConfig.addShortcode('ecran', (nom, description, legende, lang = 'fr') =>
    `<figure class="ecran"><div class="ecran__vue graphite cut" data-kind="product" role="region" tabindex="0" aria-label="${lang === 'en' ? `Screen capture of kdvc (${nom}), scrollable` : `Capture de kdvc (${nom}), à faire défiler`}"><pre class="tui" role="img" aria-label="${description.replace(/"/g, '&quot;')}">${ansi(capture(nom))}</pre></div>${legende ? `<figcaption>${legende}</figcaption>` : ''}</figure>`);
  eleventyConfig.addShortcode('champ', (lang) => {
    const top = fichiersDuTop(capture('top'));
    return champ(['machine-virtuelle.qcow2', 'couverture.psd', 'notes-serveur.tar.zst'].map((nom) => top.find((f) => f.nom === nom)), 5, lang);
  });
  eleventyConfig.addGlobalData('exemple', () => {
    const versions = versionsDuFichier(capture('versions'));
    return { versions, choix: [1, 2, 3, 5, 10].map((n) => ({ n, ...libere(versions, n) })) };
  });

  eleventyConfig.addCollection('guides', (api) => api.getFilteredByGlob('src/guides/*.md').sort((a, b) => a.data.ordre - b.data.ordre));
  eleventyConfig.addCollection('guidesEn', (api) => api.getFilteredByGlob('src/en/*.md').sort((a, b) => a.data.ordre - b.data.ordre));
  eleventyConfig.addFilter('dateLongue', dateLongue);
  eleventyConfig.addFilter('dateIso', (d) => d.toISOString().slice(0, 10));
  eleventyConfig.addFilter('json', (v) => JSON.stringify(v).replace(/</g, '\\u003c'));
  eleventyConfig.addTransform('typographie', function (contenu) {
    // Un bloc de commandes plus large que la page défile aussi au clavier.
    if (!this.page.outputPath?.endsWith('.html')) return contenu;
    const texte = contenu.includes('<html lang="en">') ? contenu : typographie(contenu);
    return texte.replaceAll('<pre><code', '<pre tabindex="0"><code');
  });
  eleventyConfig.on('eleventy.after', ({ dir }) => indexnow(dir.output, 'https://kdvc.sylvain.dev'));
  return { dir: { input: 'src', output: '_site' }, htmlTemplateEngine: 'njk', markdownTemplateEngine: 'njk' };
}
