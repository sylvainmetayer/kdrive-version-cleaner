// Après `eleventy` (npm test fait les deux) : lit le site construit dans _site/.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { ansi, libere, typographie } from '../rendu.js';

const racine = join(import.meta.dirname, '..');
const lire = (f) => readFileSync(join(racine, f), 'utf8');
const URL_SITE = 'https://kdvc.sylvain.dev';
const chemins = ['/', '/liberer-espace-kdrive/', '/supprimer-anciennes-versions-kdrive/', '/installer-kdvc/', '/kdrive-ligne-de-commande/'];
const anglais = ['/en/', '/en/delete-old-versions-kdrive/'];
const pages = Object.fromEntries([...chemins, ...anglais].map((c) => [c, lire(`_site${c}index.html`)]));
const un = (html, re) => re.exec(html)?.[1].replaceAll('&#39;', "'").replaceAll('&quot;', '"').replaceAll('&amp;', '&');
const meta = (html, cle) => un(html, new RegExp(`<meta (?:property|name)="${cle}" content="([^"]*)"`));

test('titre, description, canonical et h1 : présents, uniques, de bonne longueur', () => {
  const vus = new Set();
  for (const [c, html] of Object.entries(pages)) {
    const titre = un(html, /<title>(.*?)<\/title>/);
    const desc = meta(html, 'description');
    assert.ok(titre.length >= 30 && titre.length <= 60, `${c} : titre de ${titre.length} caractères`);
    assert.ok(desc.length >= 110 && desc.length <= 160, `${c} : description de ${desc.length} caractères`);
    for (const t of [titre, desc]) { assert.ok(!vus.has(t), `${c} : doublon`); vus.add(t); }
    assert.match(titre + desc, /kDrive/);
    assert.equal(html.match(/<h1[\s>]/g).length, 1, `${c} : un seul h1`);
    assert.ok(html.includes(`<link rel="canonical" href="${URL_SITE}${c}">`), `${c} : canonical`);
    assert.doesNotMatch(html, /noindex/);
    assert.ok(existsSync(join(racine, '_site', meta(html, 'og:image').slice(URL_SITE.length))), `${c} : image de partage`);
  }
});

test('pages anglaises : langue, hreflang réciproques et textes traduits', () => {
  for (const [fr, en] of [['/', '/en/'], ['/supprimer-anciennes-versions-kdrive/', '/en/delete-old-versions-kdrive/']]) {
    assert.match(pages[en], /<html lang="en">/);
    for (const c of [fr, en]) {
      for (const [l, u] of [['fr', fr], ['en', en], ['x-default', fr]]) assert.ok(pages[c].includes(`<link rel="alternate" hreflang="${l}" href="${URL_SITE}${u}">`), `${c} : hreflang ${l}`);
    }
    assert.doesNotMatch(pages[en], /Télécharger|Mis à jour|Aller au contenu|undefined/, en);
  }
  assert.doesNotMatch(pages['/installer-kdvc/'], /hreflang="x-default"/);
});

test('niveaux de titres sans saut', () => {
  for (const [c, html] of Object.entries(pages)) {
    let avant = 0;
    for (const [, n] of html.matchAll(/<h([1-6])[\s>]/g)) { assert.ok(n - avant <= 1, `${c} : h${n} après h${avant}`); avant = Number(n); }
  }
});

test('liens internes, ancres et ressources existent ; chaque guide est lié depuis toutes les pages', () => {
  for (const [c, html] of Object.entries({ ...pages, '/404.html': lire('_site/404.html') })) {
    for (const [, url] of html.matchAll(/(?:href|src)="([^"]+)"/g)) {
      if (/^(https?:|mailto:)/.test(url)) continue;
      const [chemin, ancre] = url.split('#');
      const fichier = chemin ? join('_site', chemin.endsWith('/') ? `${chemin}index.html` : chemin) : null;
      if (fichier) assert.ok(existsSync(join(racine, fichier)), `${c} : ${url}`);
      if (ancre) assert.match(fichier ? lire(fichier) : html, new RegExp(`\\sid="${ancre}"`), `${c} : ${url}`);
    }
    for (const guide of (c.startsWith('/en/') ? anglais : chemins).slice(1)) assert.ok(html.includes(`href="${guide}"`), `${c} sans lien vers ${guide}`);
  }
});

test('sitemap et robots', () => {
  const locs = [...lire('_site/sitemap.xml').matchAll(/<loc>(.*?)<\/loc><lastmod>\d{4}-\d\d-\d\d<\/lastmod>/g)].map((m) => m[1]);
  assert.deepEqual(locs.sort(), [...chemins, ...anglais].map((c) => URL_SITE + c).sort());
  assert.match(lire('_site/robots.txt'), /^Sitemap: https:\/\/kdvc\.sylvain\.dev\/sitemap\.xml$/m);
  assert.match(lire('_site/404.html'), /<meta name="robots" content="noindex">/);
});

test('données structurées valides, sans note ni avis', () => {
  for (const [c, html] of Object.entries(pages)) {
    const graphe = JSON.parse(un(html, /<script type="application\/ld\+json">(.*?)<\/script>/s))['@graph'];
    const types = graphe.map((n) => n['@type']);
    assert.deepEqual(types, c === '/' || c === '/en/' ? ['Person', 'WebSite', 'SoftwareApplication'] : ['Person', 'TechArticle', 'BreadcrumbList']);
    assert.doesNotMatch(JSON.stringify(graphe), /aggregateRating|"review"/i);
  }
});

test('téléchargements : version de Cargo.toml et cibles produites par release.yml', () => {
  const version = un(lire('../Cargo.toml'), /^version = "([^"]+)"/m);
  const release = lire('../.github/workflows/release.yml');
  const liens = [...pages['/'].matchAll(/href="([^"]+)" download/g)].map((m) => m[1]);
  assert.equal(liens.length, 5);
  for (const lien of liens) {
    const [, v, cible] = /\/v([\d.]+)\/kdvc-v[\d.]+-(.+?)\.(?:tar\.gz|zip)$/.exec(lien);
    assert.equal(v, version);
    assert.ok(release.includes(cible), cible);
  }
});

test('aucune ressource externe, ni script ou style en ligne (CSP)', () => {
  for (const html of Object.values(pages)) {
    assert.doesNotMatch(html, /<script(?![^>]*(?:\ssrc="\/|type="application\/ld\+json"))/);
    assert.doesNotMatch(html, /\sstyle="|<style|<img[^>]+src="http|<link rel="(?:stylesheet|preload)" href="http/);
  }
});

test('Node : même version dans wrangler.toml, mise.toml et .node-version', () => {
  const v = lire('.node-version').trim();
  assert.equal(un(lire('wrangler.toml'), /^NODE_VERSION = "([^"]+)"/m), v);
  assert.equal(un(lire('mise.toml'), /^node = "([^"]+)"/m), v);
});

test('rendu : ANSI, règle de nettoyage et typographie', () => {
  assert.equal(ansi('a\x1b[1m\x1b[38;5;6m<b>\x1b[0m c'), 'a<span class="s1 f6">&lt;b&gt;</span> c');
  assert.throws(() => ansi('\x1b[95mx'), /non géré/);
  const versions = [{ go: 3 }, { go: 2 }, { go: 1 }];
  assert.deepEqual(libere(versions, 1), { nombre: 3, go: '6' });
  assert.deepEqual(libere(versions, 3), { nombre: 1, go: '1' });
  assert.equal(typographie('<p>L\'outil : « oui » ?</p><pre>l\'x : ?</pre><p>d&#39;un</p>'), '<p>L’outil\u00a0: «\u00a0oui\u00a0»\u00a0?</p><pre>l\'x : ?</pre><p>d’un</p>');
});
