import fs from 'node:fs';
import path from 'node:path';
import { Marked } from 'marked';
import crypto from 'node:crypto';
import { fileURLToPath } from 'node:url';

const allLocales = {
  en: ['English', 'Documentation', 'Contents', 'In this document'],
  fr: ['Français', 'Documentation', 'Sommaire', 'Dans ce document'],
  es: ['Español', 'Documentación', 'Contenido', 'En este documento'],
  de: ['Deutsch', 'Dokumentation', 'Inhalt', 'In diesem Dokument'],
  ru: ['Русский', 'Документация', 'Содержание', 'В этом документе'],
};

// A translated chapter is src/manual/<lang>/<chapter>.md: Markdown whose
// first line names the English source it was translated from, and whose
// headings end in {#id}, the English heading's ID, so that links and anchors
// stay the same in every language (manual-tool.mjs makes and checks them).
// Only the languages whose every chapter is translated are published:
// English always, the others once their whole manual is there.
const here = path.dirname(fileURLToPath(import.meta.url));
const docFiles = fs.readdirSync(path.join(here, '../../docs')).filter(f => f.endsWith('.md'));
export const translationPath = (lang, file) => path.join(here, 'manual', lang, file);
const locales = Object.fromEntries(Object.entries(allLocales).filter(([lang]) =>
  lang === 'en' || docFiles.every(f => fs.existsSync(translationPath(lang, f)))
));
export const translatedLanguages = Object.keys(allLocales).filter(l => l !== 'en');

export function languageLinks(url, chapter = 'guide', anchor = '', current = '') {
  return `<nav class="manual-languages" aria-label="Languages">${Object.entries(locales).map(([lang, [name]]) =>
    `<a href="${url(`/guide/${lang}/${chapter}/`)}${anchor}" lang="${lang}" hreflang="${lang}"${lang === current ? ' aria-current="page"' : ''}>${name}</a>`
  ).join('')}</nav>`;
}

// The ID English gives a heading's text, before numbering repeated ones.
export function headingId(html) {
  return html.replace(/<[^>]+>/g, '').replace(/&#39;|&quot;|&amp;/g, '').toLowerCase().replace(/[^\p{L}\p{N}\s_-]/gu, '').replace(/\s/g, '-');
}

// Renders a chapter: English names its headings from their text, a
// translation takes the English ID from the {#id} each heading ends in.
export function article(source, files, repo, esc) {
  const headings = new Map();
  function resolve(href) {
    if (/^(https?:|mailto:|#)/.test(href)) return href;
    const [file, hash] = href.split('#');
    if (files.includes(file)) return `../${file.slice(0, -3)}/${hash ? '#' + hash : ''}`;
    if (/^(images|assets)\//.test(file)) return '../../../' + href;
    return repo + '/blob/main/' + path.posix.normalize('docs/' + href);
  }
  const parser = new Marked();
  parser.use({ renderer: {
    heading({ tokens, depth }) {
      let title = this.parser.parseInline(tokens);
      const given = title.match(/\s*\{#([^}\s]+)\}\s*$/);
      if (given) {
        title = title.slice(0, given.index);
        return `<h${depth} id="${esc(given[1])}">${title}</h${depth}>\n`;
      }
      const base = headingId(title);
      const count = headings.get(base) || 0;
      headings.set(base, count + 1);
      return `<h${depth} id="${esc(base + (count ? '-' + count : ''))}">${title}</h${depth}>\n`;
    },
    link({ href, tokens }) {
      return `<a href="${esc(resolve(href))}">${this.parser.parseInline(tokens)}</a>`;
    },
    image({ href, text }) {
      return `<img src="${esc(resolve(href))}" alt="${esc(text)}" loading="lazy">`;
    },
  } });
  return parser.parse(source);
}

export function writeManual({ docs, translations, repo, url, esc, write }) {
  const files = fs.readdirSync(docs).filter(f => f.endsWith('.md')).sort((a, b) =>
    Number(b === 'guide.md') - Number(a === 'guide.md') || a.localeCompare(b)
  );
  for (const [lang, [, manual, contents, onPage]] of Object.entries(locales)) {
    const chapters = files.map(file => {
      const slug = file.slice(0, -3);
      const source = fs.readFileSync(lang === 'en' ? path.join(docs, file) : path.join(translations, lang, file), 'utf8');
      const html = article(source, files, repo, esc);
      const title = html.match(/<h1[^>]*>([\s\S]*?)<\/h1>/)?.[1].replace(/<[^>]+>/g, '') || slug;
      return { slug, article: html, title };
    });
    const indexBody = chapters.map(c => `<li><a class="text-link" href="${c.slug}/">${c.title}</a></li>`).join('');
    const indexLanguages = Object.entries(locales).map(([l, [name]]) =>
      `<a href="../${l}/" lang="${l}" hreflang="${l}"${l === lang ? ' aria-current="page"' : ''}>${name}</a>`
    ).join('');
    write(`/guide/${lang}/`, `<!doctype html><html lang="${lang}"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1"><title>${manual} · Massif</title><link rel="stylesheet" href="${url('/assets/style.css')}"></head>
<body><main class="page manual"><a class="brand" href="${url('/')}">Massif</a><h1>${manual}</h1><nav class="manual-languages" aria-label="Languages">${indexLanguages}</nav><nav aria-label="${contents}"><ul class="manual-index">${indexBody}</ul></nav></main></body></html>`);
    for (const { slug, article, title } of chapters) {
      const chaptersNav = chapters.map(c => `<a href="../${c.slug}/"${slug === c.slug ? ' aria-current="page"' : ''}>${c.title}</a>`).join('');
      const sections = [...article.matchAll(/<h2 id="([^"]*)">([\s\S]*?)<\/h2>/g)].map(([, id, label]) =>
        `<a href="#${id}">${label.replace(/<[^>]+>/g, '')}</a>`
      ).join('');
      const alternates = Object.keys(locales).map(l =>
        `<link rel="alternate" hreflang="${l}" href="${url(`/guide/${l}/${slug}/`)}">`
      ).join('');
      write(`/guide/${lang}/${slug}/`, `<!doctype html>
<html lang="${lang}"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">
<title>${title} · Massif</title>${alternates}<link rel="icon" href="${url('/assets/icon.png')}"><link rel="stylesheet" href="${url('/assets/style.css')}"></head>
<body><header class="top"><div class="top-in"><a class="brand" href="${url('/')}"><img src="${url('/assets/icon.png')}" alt="" width="24" height="24">Massif</a><a href="../">${manual}</a></div></header>
<main class="page manual"><div class="manual-controls">${languageLinks(url, slug, '', lang)}
<details><summary>${contents}</summary><nav>${chaptersNav}</nav></details>
${sections ? `<details><summary>${onPage}</summary><nav>${sections}</nav></details>` : ''}</div>
<article class="prose">${article}</article></main></body></html>`);
    }
  }
  return (files.length + 1) * Object.keys(locales).length;
}

const docsDir = path.join(here, '../../docs');
const englishSource = (file) => fs.readFileSync(path.join(docsDir, file), 'utf8');
// Git's blob ID of a text, as `git hash-object` gives it.
export const blob = (text) => { const b = Buffer.from(text); return crypto.createHash('sha1').update(`blob ${b.length}\0`).update(b).digest('hex'); };
const plainEsc = (s) => String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
// The heading IDs of a chapter, in order.
export const ids = (source) => [...article(source, docFiles, '', plainEsc).matchAll(/<h[1-6] id="([^"]*)"/g)].map(m => m[1]);
const sourceOf = (text) => text.match(/^<!-- source: ([0-9a-f]{40}) -->/)?.[1];

// What is wrong with the translations: missing chapters, chapters changed in
// English since they were translated, headings that differ from English.
export function staleTranslations() {
  const problems = [];
  for (const lang of translatedLanguages) {
    for (const file of docFiles) {
      const p = translationPath(lang, file);
      if (!fs.existsSync(p)) { problems.push(`${lang}/${file}: not translated`); continue; }
      const text = fs.readFileSync(p, 'utf8');
      const from = sourceOf(text), now = blob(englishSource(file));
      if (from !== now) problems.push(`${lang}/${file}: English changed since its translation (git diff ${from || '?'} ${now} shows how)`);
      const want = ids(englishSource(file)), got = ids(text.replace(/^<!-- source: .* -->\n/, ''));
      const missing = want.filter(id => !got.includes(id)), extra = got.filter(id => !want.includes(id));
      if (missing.length || extra.length) problems.push(`${lang}/${file}: headings differ from English${missing.length ? `, missing #${missing.join(' #')}` : ''}${extra.length ? `, not in English #${extra.join(' #')}` : ''}`);
    }
  }
  return problems;
}

