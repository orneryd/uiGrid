import { readFile, writeFile, mkdtemp, rm } from 'node:fs/promises';
import { resolve } from 'node:path';
import { pathToFileURL } from 'node:url';
import { JSDOM } from 'jsdom';
import components from '@ornery/web-components/vite';

const plugin = components();
const dom = new JSDOM();
globalThis.DOMParser = dom.window.DOMParser;
const scratch = await mkdtemp(resolve('.compile-'));
try {
  for (const name of ['frame', 'header', 'cell', 'row', 'pager', 'filter', 'editor', 'group', 'pin', 'checkbox', 'select-all']) {
    const file = resolve(name + '.html');
    const html = await readFile(file, 'utf8');
    // Only compile reviewed files. No grid data enters the loader or its expression evaluator.
    const props = Object.fromEntries([...html.matchAll(/\$\{props\.(\w+)\}/g)].map(([, key]) => [key, '{' + key + '}']));
    const module = resolve(scratch, name + '.mjs');
    await writeFile(module, await plugin.transform.call({}, html, file));
    const template = (await import(pathToFileURL(module))).default;
    const nodes = template(props).filter(node => node.nodeType !== 3 || node.textContent.trim());
    if (nodes.length !== 1) throw Error('Expected one element in ' + name);
    const format = nodes[0].outerHTML.trim();
    const output = resolve(name + '.fmt');
    if (process.argv.includes('--check')) {
      if (await readFile(output, 'utf8') !== format) throw Error('Rebuild ' + name);
    } else await writeFile(output, format);
  }
} finally {
  dom.window.close();
  await rm(scratch, { recursive: true });
}
