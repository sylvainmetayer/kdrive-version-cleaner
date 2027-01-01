import { readFileSync } from 'node:fs';

// Version publiée, lue dans Cargo.toml.
// shortcut: entre le commit de version et la fin de release.yml, les liens de téléchargement sont en 404
// (quelques minutes) ; passer à l'API des releases si le tag ne suit plus le commit aussitôt.
const version = /^version = "([^"]+)"/m.exec(readFileSync(new URL('../../../Cargo.toml', import.meta.url), 'utf8'))[1];
const repo = 'https://github.com/sylvainmetayer/kdrive-version-cleaner';
const archive = (cible, ext = 'tar.gz') => `${repo}/releases/download/v${version}/kdvc-v${version}-${cible}.${ext}`;

export default {
  name: 'kdvc',
  url: 'https://kdvc.sylvain.dev',
  repo,
  version,
  author: { id: 'https://www.sylvain.dev/#me', name: 'Sylvain Métayer', url: 'https://www.sylvain.dev/', sameAs: ['https://github.com/sylvainmetayer'] },
  telechargements: [
    { systeme: 'Linux', machine: 'PC 64 bits, toutes distributions', machineEn: '64-bit PC, any distribution', format: 'tar.gz', url: archive('x86_64-unknown-linux-musl') },
    { systeme: 'Linux ARM', machine: 'Raspberry Pi et serveurs 64 bits, à partir de Debian 13 ou Ubuntu 24.04', machineEn: 'Raspberry Pi and 64-bit servers, from Debian 13 or Ubuntu 24.04', format: 'tar.gz', url: archive('aarch64-unknown-linux-gnu') },
    { systeme: 'macOS', machine: 'Mac avec puce Apple', machineEn: 'Mac with an Apple chip', format: 'tar.gz', url: archive('aarch64-apple-darwin') },
    { systeme: 'macOS Intel', machine: 'Mac avec processeur Intel', machineEn: 'Mac with an Intel processor', format: 'tar.gz', url: archive('x86_64-apple-darwin') },
    { systeme: 'Windows', machine: 'PC 64 bits', machineEn: '64-bit PC', format: 'zip', url: archive('x86_64-pc-windows-msvc', 'zip') },
  ],
};
