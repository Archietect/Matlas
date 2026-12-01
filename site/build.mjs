// Builds Massif's website into site/dist from the repository itself: the
// guide from docs/*.md, "What's new" from .github/RELEASE_NOTES.md, the
// figures and renders from docs/assets, the downloads from GitHub's API.
//
//   node build.mjs            build into dist/
//   node build.mjs --serve    build, then serve dist/ on http://localhost:4321
//
// SITE_BASE sets the path the site lives under (the Pages workflow passes
// "/Massif" for https://m-u-c-k-a.github.io/Massif/, "" for a domain).
// GITHUB_TOKEN, when set, is sent to GitHub's API to raise its rate limit.

import fs from 'node:fs';
import path from 'node:path';
import http from 'node:http';
import { fileURLToPath } from 'node:url';
import { Marked } from 'marked';
import config from './site.config.mjs';
import { languageLinks, staleTranslations, writeManual } from './src/manual.mjs';
import { home } from './src/home.mjs';
import { faq } from './src/faq.mjs';
import { groups } from './src/guide.mjs';

const here = path.dirname(fileURLToPath(import.meta.url));
const root = path.resolve(here, '..');
const out = path.join(here, 'dist');
const BASE = (process.env.SITE_BASE || '').replace(/\/+$/, '');
const REPO = `https://github.com/${config.repo}`;
const url = (p) => BASE + p;
const read = (p) => fs.readFileSync(path.join(root, p), 'utf8');

const esc = (s) => String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
const slug = (s) => s.toLowerCase().replace(/<[^>]+>/g, '').replace(/[^\p{L}\p{N}\s-]/gu, '').trim().replace(/\s/g, '-');
const plain = (md) => md.replace(/\*\*|`|\*/g, '').replace(/\[([^\]]+)\]\([^)]+\)/g, '$1');

// ── Releases ────────────────────────────────────────────────────────────

async function releases() {
  try {
    const headers = { 'User-Agent': 'massif-site-build', Accept: 'application/vnd.github.full+json' };
    if (process.env.GITHUB_TOKEN) headers.Authorization = `Bearer ${process.env.GITHUB_TOKEN}`;
    const list = [];
    for (let page = 1; ; page++) {
      const res = await fetch(`https://api.github.com/repos/${config.repo}/releases?per_page=100&page=${page}`, { headers, signal: AbortSignal.timeout(15000) });
      if (!res.ok) throw new Error(`GitHub answered ${res.status}`);
      const batch = await res.json();
      list.push(...batch.filter((r) => !r.draft));
      if (batch.length < 100) break;
    }
    return list.map((r) => ({
      version: r.tag_name.replace(/^v/, ''),
      route: `/whats-new/${encodeURIComponent(r.tag_name)}/`,
      preview: r.prerelease,
      notes: r.body_html || (r.body ? `<pre class="raw-notes">${esc(r.body)}</pre>` : '<p>No release notes were published for this version.</p>'),
      date: r.published_at,
      url: r.html_url,
      assets: r.assets.map((a) => ({ name: a.name, size: a.size, url: a.browser_download_url })),
    }));
  } catch (e) {
    console.warn(`No releases from GitHub (${e.message}): the download buttons link to the releases page.`);
    return [];
  }
}

const packages = [
  { id: 'windows', label: 'Windows ZIP', format: 'ZIP', pattern: /^Massif-.*windows.*\.zip$/i },
  { id: 'macos', label: 'macOS DMG', format: 'DMG', pattern: /^Massif-.*macos\.dmg$/i },
  { id: 'macos-zip', label: 'macOS ZIP', format: 'ZIP', pattern: /^Massif-.*macos\.zip$/i },
  { id: 'linux', label: 'Linux TAR.GZ', format: 'TAR.GZ', pattern: /^Massif-.*linux.*\.tar\.gz$/i },
  { id: 'cli', label: 'macOS CLI', format: 'ZIP', pattern: /^massif-cli-.*macos\.zip$/i },
];

function releaseFiles(release) {
  if (!release) return [];
  return packages.flatMap(({ pattern, id, label, format }) => {
    const asset = release.assets.find((a) => pattern.test(a.name));
    return asset ? [{ ...asset, id, label, format }] : [];
  });
}

const sizeLabel = (bytes) => `${(bytes / 1e6).toLocaleString('en-GB', { maximumFractionDigits: 1 })} MB`;

// ── Markdown ────────────────────────────────────────────────────────────

// docs/*.md split into pages at their `##` headings: the text before the
// first one is the document's own page.
function splitDoc(file, base, title) {
  const src = read(file)
    .replace(/^# .*\n/, '')
    .replace(/^\[← Back to the README\]\(.*\)\n/m, '');
  const parts = src.split(/^(?=## )/m);
  const intro = parts.shift().replace(/^(- \[.*\]\(#.*\)\n)+/m, '').trim();
  const pages = [{ title, slug: '', path: base, md: intro, file }];
  for (const p of parts) {
    const t = p.match(/^## (.*)/)[1].trim();
    pages.push({ title: t, slug: slug(t), path: `${base}${slug(t)}/`, md: p.replace(/^## .*\n/, '').trim(), file });
  }
  return pages;
}

const guide = splitDoc('docs/guide.md', '/guide/', 'Using Massif');
const graphs = splitDoc('docs/terrain-graphs.md', '/guide/terrain-graphs/', 'Terrain graphs');
// In the order and the groups of src/guide.mjs; a section not listed there
// still gets its page, under "More".
const docPages = [];
{
  const all = [...guide, ...graphs], listed = new Set();
  for (const [group, items] of groups) for (const [d, s, title, summary] of items) {
    const p = all.find((q) => q.file.endsWith(d === 'g' ? '/guide.md' : '/terrain-graphs.md') && q.slug === s);
    if (!p) { console.warn(`src/guide.mjs names ${d}:${s}, which the docs no longer have.`); continue; }
    Object.assign(p, { group, summary }, title ? { title } : {});
    docPages.push(p);
    listed.add(p);
  }
  for (const p of all) if (!listed.has(p)) docPages.push(Object.assign(p, { group: 'More', summary: '' }));
}

// Where every heading of the docs ended up: "guide.md#rivers" → its page.
const anchors = new Map();
for (const p of docPages) {
  const doc = path.basename(p.file);
  if (p.slug) anchors.set(`${doc}#${p.slug}`, p.path);
  else anchors.set(doc, p.path);
  for (const m of p.md.matchAll(/^#{3,4} (.*)/gm)) {
    const k = `${doc}#${slug(m[1])}`;
    if (!anchors.has(k)) anchors.set(k, `${p.path}#${slug(m[1])}`);
  }
}

function resolveLink(href, file) {
  if (/^(https?:|mailto:)/.test(href) || href.startsWith('/')) return href;
  const doc = path.basename(file);
  if (href.startsWith('#')) return url(anchors.get(`${doc}#${href.slice(1)}`) || anchors.get(doc));
  const [p, hash] = href.split('#');
  const target = path.normalize(path.join(path.dirname(file), p));
  if (/^docs\/assets\/(workspaces|renders)\//.test(target)) return url(target.slice(4));
  if (target.startsWith('docs/images/')) return url(target.slice(4));
  if (target === 'README.md') return url('/');
  if (target.startsWith('docs/') && anchors.has(path.basename(target))) {
    const key = hash ? `${path.basename(target)}#${hash}` : path.basename(target);
    return url(anchors.get(key) || anchors.get(path.basename(target)));
  }
  if (/^docs\/[^/]+\.md$/.test(target) && fs.existsSync(path.join(root, target))) {
    return url(`/guide/en/${path.basename(target, '.md')}/${hash ? '#' + hash : ''}`);
  }
  return `${REPO}/${/\.\w+$/.test(target) ? 'blob' : 'tree'}/main/${target}${hash ? '#' + hash : ''}`;
}

function markdown(md, file = 'docs/guide.md', opts = {}) {
  const m = new Marked({ gfm: true });
  m.use({
    renderer: {
      heading({ tokens, depth, text }) {
        const inner = this.parser.parseInline(tokens);
        const level = Math.min(6, depth + (opts.shift || 0));
        const id = slug(text);
        return `<h${level} id="${id}"><a class="anchor" href="#${id}" aria-hidden="true" tabindex="-1">#</a>${inner}</h${level}>\n`;
      },
      image({ href, title, text }) {
        const src = resolveLink(href, file);
        return `<img src="${esc(src)}" alt="${esc(text)}"${title ? ` title="${esc(title)}"` : ''} loading="lazy" decoding="async">`;
      },
      link({ href, title, tokens }) {
        const h = resolveLink(href, file);
        const ext = /^https?:/.test(h) && !h.startsWith(config.url || '\0');
        return `<a href="${esc(h)}"${title ? ` title="${esc(title)}"` : ''}${ext ? ' rel="noopener"' : ''}>${this.parser.parseInline(tokens)}</a>`;
      },
    },
  });
  return m.parse(md).replace(/<table>/g, '<div class="table-wrap"><table>').replace(/<\/table>/g, '</table></div>');
}

// ── Release notes ───────────────────────────────────────────────────────

function releaseNotes() {
  const src = read('.github/RELEASE_NOTES.md');
  const sections = src.split(/^(?=## )/m).slice(1);
  const versions = [];
  let earlier = '';
  for (const s of sections) {
    const head = s.match(/^## (.*)/)[1].trim();
    const body = s.replace(/^## .*\n/, '').trim();
    const v = head.match(/^New in (\d+\.\d+\.\d+)/);
    if (v) {
      const entries = body.split(/\n\s*\n/).map((para) => {
        const m = para.match(/^\*\*([^*]+?[.!?])\*\*\s*([\s\S]*)$/);
        return m ? { title: m[1].replace(/\.$/, ''), md: m[2] } : { title: '', md: para };
      });
      versions.push({ version: v[1], entries });
    } else if (head === 'Earlier') earlier = body;
  }
  return { versions, earlier };
}

// ── Page shell ──────────────────────────────────────────────────────────

const icon = {
  github: '<svg viewBox="0 0 16 16" width="16" height="16" aria-hidden="true"><path fill="currentColor" d="M8 0C3.58 0 0 3.58 0 8a8 8 0 0 0 5.47 7.59c.4.07.55-.17.55-.38v-1.33c-2.23.48-2.7-1.07-2.7-1.07-.36-.92-.89-1.17-.89-1.17-.73-.5.05-.49.05-.49.8.06 1.23.83 1.23.83.72 1.22 1.88.87 2.33.66.07-.52.28-.87.5-1.07-1.78-.2-3.65-.89-3.65-3.95 0-.87.31-1.59.82-2.15-.08-.2-.36-1.02.08-2.12 0 0 .67-.22 2.2.82a7.6 7.6 0 0 1 4 0c1.53-1.04 2.2-.82 2.2-.82.44 1.1.16 1.92.08 2.12.51.56.82 1.27.82 2.15 0 3.07-1.87 3.75-3.65 3.95.29.25.54.73.54 1.48v2.2c0 .21.15.46.55.38A8 8 0 0 0 16 8c0-4.42-3.58-8-8-8Z"/></svg>',
  discord: '<svg viewBox="0 0 24 24" width="16" height="16" aria-hidden="true"><path fill="currentColor" d="M20.32 4.37a19.8 19.8 0 0 0-4.89-1.52.07.07 0 0 0-.08.04c-.21.38-.44.87-.61 1.25a18.27 18.27 0 0 0-5.49 0 12.64 12.64 0 0 0-.62-1.25.08.08 0 0 0-.08-.04 19.74 19.74 0 0 0-4.88 1.52.07.07 0 0 0-.03.03C.53 9.05-.32 13.58.1 18.06a.08.08 0 0 0 .03.06 19.9 19.9 0 0 0 5.99 3.03.08.08 0 0 0 .08-.03c.46-.63.87-1.3 1.23-1.99a.08.08 0 0 0-.04-.11 13.1 13.1 0 0 1-1.87-.89.08.08 0 0 1-.01-.13l.37-.29a.07.07 0 0 1 .08-.01c3.93 1.79 8.18 1.79 12.06 0a.07.07 0 0 1 .08.01l.37.29a.08.08 0 0 1-.01.13c-.6.35-1.22.65-1.87.89a.08.08 0 0 0-.04.11c.36.7.77 1.36 1.22 1.99a.08.08 0 0 0 .08.03 19.84 19.84 0 0 0 6.01-3.03.08.08 0 0 0 .03-.06c.5-5.18-.84-9.67-3.55-13.66a.06.06 0 0 0-.03-.03ZM8.02 15.33c-1.18 0-2.16-1.09-2.16-2.42s.96-2.42 2.16-2.42c1.21 0 2.18 1.1 2.16 2.42 0 1.33-.96 2.42-2.16 2.42Zm7.97 0c-1.18 0-2.15-1.09-2.15-2.42s.95-2.42 2.15-2.42c1.21 0 2.18 1.1 2.16 2.42 0 1.33-.95 2.42-2.16 2.42Z"/></svg>',
  sun: '<svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" aria-hidden="true"><circle cx="12" cy="12" r="4"/><path d="M12 2v2M12 20v2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M2 12h2M20 12h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4"/></svg>',
  moon: '<svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M20 14.5A8 8 0 0 1 9.5 4a8 8 0 1 0 10.5 10.5Z"/></svg>',
  menu: '<svg class="i-menu" viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" aria-hidden="true"><path d="M4 7h16M4 12h16M4 17h16"/></svg>',
  close: '<svg class="i-close" viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" aria-hidden="true"><path d="M6 6l12 12M18 6 6 18"/></svg>',
  list: '<svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M9 6h11M9 12h11M9 18h11M4.5 6h.01M4.5 12h.01M4.5 18h.01"/></svg>',
  search: '<svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" aria-hidden="true"><circle cx="11" cy="11" r="6.5"/><path d="m16 16 4.5 4.5"/></svg>',
  chevron: '<svg viewBox="0 0 16 16" width="14" height="14" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="m4 6 4 4 4-4"/></svg>',
  heart: '<svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M12 20s-7.5-4.6-7.5-10A4.3 4.3 0 0 1 12 7.3 4.3 4.3 0 0 1 19.5 10c0 5.4-7.5 10-7.5 10Z"/></svg>',
};

const nav = [
  ['Features', '/#features'],
  ['Guide', '/guide/'],
  ["What's new", '/whats-new/'],
  ['FAQ', '/faq/'],
];

function shell({ title, description, active = '', body, wide = false, route = '/' }) {
  const full = title ? `${title} · Massif` : 'Massif · The map editor for Minecraft';
  const desc = description || 'Massif is a free, open-source world editor for Minecraft Java Edition. Paint maps, create terrain with nodes and sculpt in 3D.';
  // The menu of narrow screens opens the guide at each group's first page.
  const guideGroups = docPages.filter((p, i) => i === 0 || docPages[i - 1].group !== p.group);
  const navLinks = nav.map(([t, h]) => `<a href="${url(h)}"${active === t ? ' aria-current="page"' : ''}>${t}</a>`).join('');
  return `<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>${esc(full)}</title>
<meta name="description" content="${esc(desc)}">
<meta property="og:title" content="${esc(full)}">
<meta property="og:description" content="${esc(desc)}">
<meta property="og:type" content="website">
<meta property="og:image" content="${config.url}/assets/workspaces/map-editor.webp">
<meta property="og:url" content="${config.url}${route}">
${route !== '/404.html' ? `<link rel="canonical" href="${config.url}${route}">` : '<meta name="robots" content="noindex">'}
<meta name="theme-color" content="#101510" media="(prefers-color-scheme: dark)">
<meta name="theme-color" content="#f5f7ef" media="(prefers-color-scheme: light)">
<link rel="icon" href="${url('/assets/icon.png')}" type="image/png">
<link rel="preload" href="${url('/assets/fonts/Geist-Variable.woff2')}" as="font" type="font/woff2" crossorigin>
<link rel="stylesheet" href="${url('/assets/style.css')}">
<script>try{var t=localStorage.getItem('massif-theme');if(t)document.documentElement.dataset.theme=t}catch(e){}</script>
<script src="${url('/assets/main.js')}" defer></script>
</head>
<body>
<a class="skip" href="#main">Skip to content</a>
<header class="top">
  <div class="top-in${wide ? ' wide' : ''}">
    <a class="brand" href="${url('/')}"><img src="${url('/assets/icon.png')}" alt="" width="24" height="24">Massif</a>
    <nav class="links" aria-label="Main">${navLinks}</nav>
    <div class="actions">
      <a class="icon-btn" href="${REPO}" aria-label="Massif on GitHub" rel="noopener">${icon.github}</a>
      ${config.discord ? `<a class="icon-btn hide-xs" href="${esc(config.discord)}" aria-label="Massif's Discord" rel="noopener">${icon.discord}</a>` : ''}
      <button class="icon-btn theme-btn" type="button" aria-label="Switch between light and dark">${icon.sun}${icon.moon}</button>
      <a class="pill pill-solid small hide-sm" href="${url('/download/')}"${active === 'Download' ? ' aria-current="page"' : ''}>Download</a>
      <button class="pill pill-ghost small menu-btn" type="button" aria-expanded="false" aria-controls="sheet">${icon.menu}${icon.close}Menu</button>
    </div>
  </div>
  <nav class="sheet" id="sheet" aria-label="Main menu" hidden>
    <div class="sheet-links">${navLinks}</div>
    ${guideGroups.length ? `<div class="sheet-guide"><h2>In the guide</h2><div>${guideGroups.map((g) => `<a href="${url(g.path)}">${esc(g.group)}</a>`).join('')}</div></div>` : ''}
    <a class="pill pill-solid big" href="${url('/download/')}">Download Massif</a>
    <div class="sheet-more"><a href="${REPO}" rel="noopener">${icon.github}GitHub</a>${config.kofi ? `<a href="${esc(config.kofi)}" rel="noopener">${icon.heart}Ko-fi</a>` : ''}${config.discord ? `<a href="${esc(config.discord)}" rel="noopener">${icon.discord}Discord</a>` : ''}</div>
  </nav>
</header>
<main id="main">
${body}
</main>
${footer()}
</body>
</html>
`;
}

function footer() {
  const community = [
    ['GitHub', REPO],
    ['Discord', config.discord],
    ['Ko-fi', config.kofi],
  ].map(([t, h]) => (h ? `<a href="${esc(h)}" rel="noopener">${t}</a>` : `<span class="soon" title="Link to come">${t} <em>soon</em></span>`)).join('');
  return `<footer class="foot">
  <div class="foot-in">
    <div class="foot-brand">
      <a class="brand" href="${url('/')}"><img src="${url('/assets/icon.png')}" alt="" width="24" height="24">Massif</a>
      <p>A map editor for Minecraft Java worlds, written in Rust. Free and open source under the GPL-3.0-or-later.</p>
    </div>
    <div class="foot-cols">
      <div><h2>Product</h2><a href="${url('/#features')}">Features</a><a href="${url('/whats-new/')}">What's new</a><a href="${url('/download/')}">Download</a></div>
      <div><h2>Learn</h2><a href="${url('/guide/')}">Guide</a><a href="${url('/guide/terrain-graphs/')}">Terrain graphs</a><a href="${url('/faq/')}">FAQ</a><a href="${REPO}/blob/main/docs/internals.md" rel="noopener">How it works</a></div>
      <div><h2>Community</h2>${community}<a href="${REPO}/issues" rel="noopener">Report a bug</a></div>
    </div>
  </div>
  <div class="foot-base"><span>Massif is not affiliated with Mojang or Microsoft. Minecraft is a trademark of Mojang Synergies AB.</span></div>
</footer>`;
}

// ── Pages ───────────────────────────────────────────────────────────────

// The guide's pages by group, with the search; in the phone's drawer, the
// current page's headings ("On this page") come first.
function sidebar(current, toc = '') {
  const names = [...new Set(docPages.map((p) => p.group))];
  const group = (g) => {
    const ps = docPages.filter((p) => p.group === g);
    return `<details class="side-group"${ps.includes(current) ? ' open' : ''}><summary>${esc(g)}</summary><div>${ps.map((p) => `<a href="${url(p.path)}"${p === current ? ' aria-current="page"' : ''}>${esc(p.title)}</a>`).join('')}</div></details>`;
  };
  return `<nav class="side" aria-label="Guide">
    <div class="search"><input type="search" placeholder="Search the guide" aria-label="Search the guide" autocomplete="off" spellcheck="false" data-search><kbd>/</kbd><div class="results" hidden></div></div>
    ${toc ? `<details class="side-group side-toc"><summary>On this page</summary><div>${toc}</div></details>` : ''}
    ${names.map(group).join('')}
  </nav>`;
}

function guidePage(p, i) {
  const prev = docPages[i - 1], next = docPages[i + 1];
  const toc = [...p.md.matchAll(/^### (.*)/gm)].map((m) => `<a href="#${slug(m[1])}">${esc(plain(m[1]))}</a>`).join('');
  const body = `<div class="docs">
  <div class="guide-bar">
    <button class="guide-open" type="button" aria-expanded="false" aria-controls="guide-drawer">${icon.list}<span class="guide-where"><span class="crumb">${esc(p.group)}</span><span class="here">${esc(p.title)}</span></span><span class="guide-all">All pages${icon.chevron}</span></button>
    <button class="icon-btn guide-find" type="button" aria-label="Search the guide" aria-controls="guide-drawer">${icon.search}</button>
  </div>
  <div class="drawer" id="guide-drawer" hidden>
    <div class="drawer-panel" role="dialog" aria-modal="true" aria-label="Guide">
      <div class="drawer-head"><strong>Guide</strong><button class="icon-btn drawer-close" type="button" aria-label="Close">${icon.close}</button></div>
      ${sidebar(p, toc)}
    </div>
  </div>
  ${sidebar(p)}
  <article class="prose">
    <p class="eyebrow">${esc(p.group)}</p>
    <h1>${esc(p.title)}</h1>
    ${languageLinks(url, path.basename(p.file, '.md'), p.slug ? '#' + p.slug : '')}
    ${p.summary ? `<p class="summary">${esc(p.summary)}</p>` : ''}
    ${markdown(p.md, p.file)}
    <nav class="pager" aria-label="Pages">
      ${prev ? `<a class="prev" href="${url(prev.path)}"><span>Previous</span>${esc(prev.title)}</a>` : '<span></span>'}
      ${next ? `<a class="next" href="${url(next.path)}"><span>Next${next.group !== p.group ? ` · ${esc(next.group)}` : ''}</span>${esc(next.title)}</a>` : '<span></span>'}
    </nav>
    <p class="edit"><a href="${REPO}/blob/main/${p.file}" rel="noopener">Edit this page on GitHub</a></p>
  </article>
  ${toc ? `<aside class="toc"><h2>On this page</h2>${toc}</aside>` : '<aside class="toc"></aside>'}
</div>`;
  return shell({ title: p.title, route: p.path, active: 'Guide', body, wide: true, description: p.summary || plain(p.md.split('\n\n')[0]).slice(0, 180) });
}

// What the guide's search box looks through.
function searchIndex() {
  return docPages.map((p) => ({
    t: p.title, g: p.group, u: url(p.path), s: p.summary,
    h: [...p.md.matchAll(/^#{3,4} (.*)/gm)].map((m) => [plain(m[1]), slug(m[1])]),
    x: plain(p.md).replace(/^#+ .*$/gm, '').replace(/\|/g, ' ').replace(/\s+/g, ' ').trim(),
  }));
}

function whatsNew(notes, rels) {
  if (rels.length) {
    const rows = rels.map((r) => `<article class="version archive-row" id="v${esc(r.version)}">
      <h2><a class="text-link" href="${url(r.route)}">Massif ${esc(r.version)}</a></h2>
      <span>${r.preview ? 'Pre-release' : 'Stable'} · ${esc(r.date.slice(0, 10))}</span>
    </article>`).join('');
    return shell({ title: "What's new", active: "What's new", route: '/whats-new/', body: `<div class="page narrow"><header class="page-head"><h1>Release notes</h1><p class="lede">Choose a version to read its complete changelog and download its files.</p></header><div class="versions-list">${rows}</div></div>` });
  }
  const dates = new Map(rels.map((r) => [r.version, r]));
  const fmt = (d) => new Date(d).toLocaleDateString('en-GB', { day: 'numeric', month: 'long', year: 'numeric' });
  const items = notes.versions.map((v) => {
    const r = dates.get(v.version);
    const meta = r ? `<a href="${esc(r.url)}" rel="noopener">${fmt(r.date)}</a>` : '';
    return `<section class="release" id="v${v.version}">
  <div class="release-head"><h2><a href="#v${v.version}">${v.version}</a></h2>${meta}</div>
  <div class="release-body">${v.entries.map((e) => `<div class="entry">${e.title ? `<h3>${markdown(e.title).replace(/^<p>|<\/p>\n?$/g, '')}</h3>` : ''}${markdown(e.md, '.github/RELEASE_NOTES.md')}</div>`).join('')}</div>
</section>`;
  }).join('\n');
  const body = `<div class="page narrow">
  <header class="page-head"><h1>What's new</h1><p class="lede">Development and release notes for Massif, newest first.</p></header>
  <div class="releases">${items}
  <section class="release" id="earlier"><div class="release-head"><h2><a href="#earlier">Earlier</a></h2></div><div class="release-body prose">${markdown(notes.earlier, '.github/RELEASE_NOTES.md')}</div></section>
  </div>
</div>`;
  return shell({ title: "What's new", route: '/whats-new/', active: "What's new", body, description: 'Every release of Massif, newest first.' });
}

function downloadPage(latest, rels) {
  const releasesUrl = `${REPO}/releases`;
  const releaseUrl = latest?.url || `${releasesUrl}/latest`;
  const latestFiles = releaseFiles(latest);
  const platforms = [
    {
      id: 'windows', label: 'Windows', requirements: 'Windows 10 or 11 · x86-64',
      steps: `<li>Extract the ZIP and open <code>Massif.exe</code>.</li>
        <li>If Microsoft Defender SmartScreen prompts you, verify that the archive came from the Massif GitHub repository before choosing <strong>More info ▸ Run anyway</strong>, when offered.</li>`,
    },
    {
      id: 'macos', label: 'macOS', requirements: 'Apple silicon and Intel · Universal',
      steps: `<li>Open the disk image and drag Massif into Applications. If you downloaded a ZIP, extract it and move Massif to Applications.</li>
        <li>If macOS blocks the first launch, verify the download source, then go to <strong>System Settings ▸ Privacy &amp; Security</strong> and use <strong>Open Anyway</strong> if available.</li>`,
    },
    {
      id: 'linux', label: 'Linux', requirements: 'x86-64 · Vulkan or OpenGL',
      steps: '<li>Extract the archive and run <code>./massif</code> from the extracted folder.</li><li>Use current drivers for your graphics card.</li>',
    },
  ];
  const crossPlatform = platforms.map(({ id, label, requirements, steps }) => {
    const file = latestFiles.find((f) => f.id === id) || (id === 'macos' && latestFiles.find((f) => f.id === 'macos-zip'));
    const zip = id === 'macos' && file?.id === 'macos' && latestFiles.find((f) => f.id === 'macos-zip');
    return `<article class="os-card" id="${id}" data-os="${id}">
      <div class="os-head"><h2>${label}</h2><p>${requirements}</p></div>
      ${file
        ? `<a class="pill pill-solid" href="${esc(file.url)}" aria-label="Download ${file.format} for ${label}">Download ${file.format}</a>
           <p class="file">${esc(file.name)} · ${sizeLabel(file.size)}</p>`
        : `<a class="pill pill-ghost" href="${esc(releaseUrl)}">Find ${label} builds on GitHub</a>`}
      ${zip ? `<a class="text-link" href="${esc(zip.url)}">Download macOS ZIP · ${sizeLabel(zip.size)}</a>` : ''}
      <details><summary>Installation</summary><ol class="steps">${steps}</ol></details>
    </article>`;
  }).join('');
  const cli = latestFiles.find((f) => f.id === 'cli');
  const notStart = docPages.find((p) => p.slug === 'if-massif-does-not-start');
  const body = `<div class="page">
  <header class="page-head download-head">
    <p class="eyebrow">${latest ? `Stable release · ${esc(latest.version)}` : 'Desktop application'}</p>
    <h1>Download Massif</h1>
    <p class="lede">Choose a build for your computer. Massif is free and open source, and uses the blocks and textures from your own installation of Minecraft Java Edition.</p>
    <p class="head-links"><a class="text-link" href="${esc(releaseUrl)}">Latest release on GitHub</a><a class="text-link" href="${url(latest?.route || '/whats-new/')}">Release notes</a><a class="text-link" href="#all-versions">All versions</a></p>
  </header>
  <div class="os-cards">${crossPlatform}</div>

  <section class="versions" id="all-versions">
    <div class="versions-head"><h2>All versions</h2><a class="text-link" href="${releasesUrl}">All releases and previews on GitHub</a></div>
    <div class="versions-list">${rels.map((r) => {
      const date = new Date(r.date);
      const formatted = date.toLocaleDateString('en-GB', { day: 'numeric', month: 'short', year: 'numeric', timeZone: 'UTC' });
      return `<details class="version">
        <summary><span class="v-name">Massif ${esc(r.version)} · ${r.preview ? 'Pre-release' : 'Stable'}</span><time class="v-date" datetime="${esc(r.date)}">${formatted}</time></summary>
        <div class="v-body">
          <div class="v-files">${releaseFiles(r).map((f) => `<a class="file-pill" href="${esc(f.url)}" title="${esc(f.name)}">${f.label}<span>${sizeLabel(f.size)}</span></a>`).join('')}</div>
          <a class="text-link" href="${url(r.route)}">Full changelog for ${esc(r.version)}</a>
        </div>
      </details>`;
    }).join('')}</div>
    ${!rels.length ? '<p class="muted">Browse previous releases on GitHub.</p>' : ''}
  </section>

  <div class="download-extras">
    <section id="command-line">
      <h2>Command line</h2>
      <p>Use <code>massif-cli</code> to create, inspect, verify, import and export worlds. It comes with the Windows and Linux packages.</p>
      <a class="text-link" href="${esc(cli?.url || releaseUrl)}">${cli ? `Download macOS CLI · ${sizeLabel(cli.size)}` : 'Find the macOS CLI on GitHub'}</a>
    </section>
    <section id="build-from-source">
      <h2>Build from source</h2>
      <p>Clone the repository and use the Rust toolchain pinned in the project.</p>
      <div class="prose"><pre><code>git clone ${REPO}.git
cd Massif
cargo run --release -p massif-app</code></pre></div>
      <a class="text-link" href="${REPO}/blob/main/docs/development.md">Development guide</a>
    </section>
  </div>

  ${notStart ? `<details class="download-help prose" id="if-massif-does-not-start"><summary>If Massif does not start</summary>${markdown(notStart.md, notStart.file, { shift: 1 })}</details>` : ''}
</div>`;
  return shell({ title: 'Download', active: 'Download', route: '/download/', body, description: 'Download Massif for Windows, macOS and Linux.' });
}

function faqPage() {
  const body = `<div class="page narrow">
  <header class="page-head"><p class="eyebrow">FAQ</p><h1>Questions</h1><p class="lede">The short answers. The <a href="${url('/guide/')}">guide</a> has the long ones.</p></header>
  <div class="faq">${faq({ url, REPO, config }).map(([q, a], i) => `<details${i === 0 ? ' open' : ''}><summary>${esc(q)}</summary><div class="prose">${markdown(a)}</div></details>`).join('')}</div>
</div>`;
  return shell({ title: 'FAQ', route: '/faq/', active: 'FAQ', body, description: 'Short answers about Massif.' });
}

function notFound() {
  return shell({ title: 'Not found', route: '/404.html', body: `<div class="page narrow center"><p class="eyebrow">404</p><h1>No block here</h1><p class="lede">This page does not exist, or not any more.</p><p><a class="pill pill-solid" href="${url('/')}">Back home</a></p></div>` });
}

// ── Write it all ────────────────────────────────────────────────────────

function write(p, html) {
  const file = path.join(out, p.endsWith('/') ? p + 'index.html' : p);
  fs.mkdirSync(path.dirname(file), { recursive: true });
  fs.writeFileSync(file, html);
}

function copyAssets() {
  const a = path.join(out, 'assets');
  fs.mkdirSync(path.join(a, 'renders'), { recursive: true });
  fs.mkdirSync(path.join(a, 'fonts'), { recursive: true });
  const guideImages = path.join(root, 'docs/images');
  if (fs.existsSync(guideImages)) fs.cpSync(guideImages, path.join(out, 'images'), { recursive: true });
  fs.cpSync(path.join(root, 'docs/assets/workspaces'), path.join(a, 'workspaces'), { recursive: true });
  for (const file of ['gradient-editor.jpg', 'gradient-patch.jpg']) {
    fs.copyFileSync(path.join(root, 'docs/assets/renders', file), path.join(a, 'renders', file));
  }
  for (const f of fs.readdirSync(path.join(here, 'src/fonts'))) fs.copyFileSync(path.join(here, 'src/fonts', f), path.join(a, 'fonts', f));
  fs.copyFileSync(path.join(root, 'crates/massif-app/assets/icon.png'), path.join(a, 'icon.png'));
  fs.copyFileSync(path.join(here, 'src/style.css'), path.join(a, 'style.css'));
  fs.copyFileSync(path.join(here, 'src/main.js'), path.join(a, 'main.js'));
}

async function build() {
  const t0 = Date.now();
  fs.rmSync(out, { recursive: true, force: true });
  const rels = (await releases()).sort((a, b) => b.date.localeCompare(a.date));
  const latest = rels.find((r) => !r.preview);
  const notes = releaseNotes();
  copyAssets();
  const ctx = { url, esc, REPO, latest };
  write('/', shell({ body: home(ctx) }));
  fs.writeFileSync(path.join(out, 'assets/search.json'), JSON.stringify(searchIndex()));
  write('/whats-new/', whatsNew(notes, rels));
  for (const r of rels) {
    const assets = r.assets.map((a) => `<a class="file-pill" href="${esc(a.url)}">${esc(a.name)} <span>${sizeLabel(a.size)}</span></a>`).join('');
    write(r.route, shell({ title: `Massif ${r.version} release notes`, route: r.route, active: "What's new", body: `<div class="page narrow">
      <header class="page-head"><p><a class="text-link" href="${url('/whats-new/')}">All release notes</a></p><p class="eyebrow">${r.preview ? 'Pre-release' : 'Stable release'} · ${esc(r.date.slice(0, 10))}</p><h1>Massif ${esc(r.version)}</h1>
      <p class="head-links"><a class="text-link" href="#files">Download files</a><a class="text-link" href="${esc(r.url)}">Original release on GitHub</a></p></header>
      <article class="prose">${r.notes}</article><section id="files"><h2>Downloads</h2><div class="v-files">${assets || 'No binaries were attached to this release.'}</div></section></div>` }));
  }
  write('/download/', downloadPage(latest, rels));
  write('/faq/', faqPage());
  docPages.forEach((p, i) => write(p.path, guidePage(p, i)));
  const manualPages = writeManual({ docs: path.join(root, 'docs'), translations: path.join(here, 'src/manual'), repo: REPO, url, esc, write });
  const stale = staleTranslations().filter(p => !p.endsWith('not translated'));
  if (stale.length) console.warn(`Translations to bring up to date (node manual-tool.mjs check):\n  ${stale.join('\n  ')}`);
  write('/404.html', notFound());
  fs.writeFileSync(path.join(out, '.nojekyll'), '');
  console.log(`Built ${docPages.length + 5 + rels.length + manualPages} pages into site/dist in ${Date.now() - t0} ms${latest ? ` (latest release ${latest.version})` : ''}.`);
}

await build();

if (process.argv.includes('--serve')) {
  const types = { '.html': 'text/html; charset=utf-8', '.css': 'text/css', '.js': 'text/javascript', '.svg': 'image/svg+xml', '.png': 'image/png', '.jpg': 'image/jpeg', '.webp': 'image/webp', '.json': 'application/json', '.woff2': 'font/woff2', '.txt': 'text/plain' };
  const port = Number(process.env.PORT || 4321);
  http.createServer((req, res) => {
    let p = decodeURIComponent(new URL(req.url, 'http://x').pathname);
    if (BASE && p.startsWith(BASE)) p = p.slice(BASE.length) || '/';
    let f = path.join(out, p);
    if (!f.startsWith(out)) return res.writeHead(403).end();
    if (fs.existsSync(f) && fs.statSync(f).isDirectory()) f = path.join(f, 'index.html');
    const ok = fs.existsSync(f);
    if (!ok) f = path.join(out, '404.html');
    res.writeHead(ok ? 200 : 404, { 'Content-Type': types[path.extname(f)] || 'application/octet-stream', 'Cache-Control': 'no-store' });
    fs.createReadStream(f).pipe(res);
  }).listen(port, '127.0.0.1', () => console.log(`Serving http://127.0.0.1:${port}${BASE}/`));
}
