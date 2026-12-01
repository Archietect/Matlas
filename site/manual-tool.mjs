// Keeps the manual's translations (src/manual/<lang>/<chapter>.md) in step
// with the English chapters in docs/.
//
//   node manual-tool.mjs skeleton <chapter>   the English chapter with each heading's {#id},
//                                             the text to translate
//   node manual-tool.mjs check [--strict]     the translations missing, made from an older
//                                             English chapter, or whose headings differ;
//                                             --strict exits with 1 when there is any
//   node manual-tool.mjs stamp <lang> <chapter>
//                                             after bringing a translation up to date, mark
//                                             it as made from the current English chapter
//
// Each translation starts with <!-- source: <git blob id of docs/<chapter>.md> -->.
// When a check calls one stale, `git diff <its id> <the current id>` shows
// what changed in English since it was translated.

import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { Marked } from 'marked';
import { blob, ids, staleTranslations, translationPath } from './src/manual.mjs';

const here = path.dirname(fileURLToPath(import.meta.url));
const docs = path.join(here, '../docs');
const english = (file) => fs.readFileSync(path.join(docs, file), 'utf8');

// The English chapter with {#id} after each heading.
export function skeleton(file) {
  const source = english(file);
  const headings = [];
  new Marked().walkTokens(new Marked().lexer(source), t => { if (t.type === 'heading') headings.push(t.raw.trimEnd()); });
  const want = ids(source);
  if (headings.length !== want.length) throw new Error(`${file}: ${headings.length} headings but ${want.length} IDs`);
  let out = '', at = 0;
  headings.forEach((raw, i) => {
    const found = source.indexOf(raw, at);
    out += source.slice(at, found + raw.length) + ` {#${want[i]}}`;
    at = found + raw.length;
  });
  return `<!-- source: ${blob(source)} -->\n` + out + source.slice(at);
}

const [command, ...args] = process.argv.slice(2);
if (command === 'skeleton') {
  process.stdout.write(skeleton(args[0].endsWith('.md') ? args[0] : args[0] + '.md'));
} else if (command === 'check') {
  const problems = staleTranslations();
  console.log(problems.length ? problems.join('\n') : 'Every translation is up to date.');
  if (problems.length && args.includes('--strict')) process.exit(1);
} else if (command === 'stamp') {
  const [lang, chapter] = args, file = chapter.endsWith('.md') ? chapter : chapter + '.md';
  const p = translationPath(lang, file);
  const text = fs.readFileSync(p, 'utf8').replace(/^<!-- source: .* -->\n/, '');
  fs.writeFileSync(p, `<!-- source: ${blob(english(file))} -->\n` + text);
} else {
  console.error('Usage: node manual-tool.mjs skeleton <chapter> | check [--strict] | stamp <lang> <chapter>');
  process.exit(2);
}
