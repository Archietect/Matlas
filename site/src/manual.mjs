import fs from 'node:fs';
import path from 'node:path';
import { Marked } from 'marked';
import { fileURLToPath } from 'node:url';

const allLocales = {
  en: ['English', 'Documentation', 'Contents', 'In this document'],
  fr: ['Français', 'Documentation', 'Sommaire', 'Dans ce document'],
  es: ['Español', 'Documentación', 'Contenido', 'En este documento'],
  de: ['Deutsch', 'Dokumentation', 'Inhalt', 'In diesem Dokument'],
  ru: ['Русский', 'Документация', 'Содержание', 'В этом документе'],
};

// Only the languages whose every chapter is translated are published:
// English always, the others once their whole manual is there.
const here = path.dirname(fileURLToPath(import.meta.url));
const docFiles = fs.readdirSync(path.join(here, '../../docs')).filter(f => f.endsWith('.md'));
const locales = Object.fromEntries(Object.entries(allLocales).filter(([lang]) =>
  lang === 'en' || docFiles.every(f => fs.existsSync(path.join(here, 'manual', lang, f.slice(0, -3) + '.html')))
));

export function languageLinks(url, chapter = 'guide', anchor = '', current = '') {
  return `<nav class="manual-languages" aria-label="Languages">${Object.entries(locales).map(([lang, [name]]) =>
    `<a href="${url(`/guide/${lang}/${chapter}/`)}${anchor}" lang="${lang}" hreflang="${lang}"${lang === current ? ' aria-current="page"' : ''}>${name}</a>`
  ).join('')}</nav>`;
}

function englishArticle(source, files, repo, esc) {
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
      const title = this.parser.parseInline(tokens);
      const base = title.replace(/<[^>]+>/g, '').replace(/&#39;|&quot;|&amp;/g, '').toLowerCase().replace(/[^\p{L}\p{N}\s_-]/gu, '').replace(/\s/g, '-');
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
      const article = lang === 'en'
        ? englishArticle(fs.readFileSync(path.join(docs, file), 'utf8'), files, repo, esc)
        : fs.readFileSync(path.join(translations, lang, slug + '.html'), 'utf8');
      const title = article.match(/<h1[^>]*>([\s\S]*?)<\/h1>/)?.[1].replace(/<[^>]+>/g, '') || slug;
      return { slug, article, title };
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
