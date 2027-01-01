// IndexNow prévient Bing (et les assistants qui s'appuient dessus) des pages nouvelles ou modifiées.
// shortcut: seul un nouveau <lastmod> signale une modification ; une page sans lastmod n'est annoncée qu'à sa création.
// shortcut: l'envoi part pendant le build, une minute avant la mise en ligne ; passer à un envoi après déploiement si Bing relit trop tôt.
import { readFileSync, writeFileSync } from 'node:fs';

// Clé publique par principe : IndexNow la relit sur /<clé>.txt.
const KEY = '8f9a13c1c5e3acb190bef98760b527ce'; // gitleaks:allow

const entries = (xml) =>
  new Map([...xml.matchAll(/<url>.*?<\/url>/gs)].map(([url]) => [/<loc>(.*?)<\/loc>/.exec(url)[1], /<lastmod>(.*?)<\/lastmod>/.exec(url)?.[1]]));

/** Adresses du sitemap construit absentes du sitemap en ligne, ou dont le lastmod a changé. */
export function changedUrls(built, live) {
  const before = entries(live);
  return [...entries(built)].filter(([loc, lastmod]) => !before.has(loc) || before.get(loc) !== lastmod).map(([loc]) => loc);
}

/** Écrit le fichier de clé ; sur la production Cloudflare Pages seulement, annonce les pages changées. Ne fait jamais échouer le build. */
export default async function indexnow(output, origin) {
  writeFileSync(`${output}/${KEY}.txt`, KEY);
  if (process.env.CF_PAGES_BRANCH !== 'main') return;
  try {
    const enLigne = await fetch(`${origin}/sitemap.xml`, { signal: AbortSignal.timeout(10_000) });
    if (!enLigne.ok) throw new Error(`sitemap en ligne : HTTP ${enLigne.status}`);
    const urlList = changedUrls(readFileSync(`${output}/sitemap.xml`, 'utf8'), await enLigne.text());
    if (!urlList.length) return;
    const reponse = await fetch('https://api.indexnow.org/indexnow', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json; charset=utf-8' },
      body: JSON.stringify({ host: new URL(origin).host, key: KEY, urlList }),
      signal: AbortSignal.timeout(10_000),
    });
    console.log(`IndexNow : ${urlList.length} page(s) annoncée(s), HTTP ${reponse.status}`);
  } catch (error) {
    console.warn(`IndexNow ignoré : ${error.message}`);
  }
}
