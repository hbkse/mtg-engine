// Writes what an engine built without the cards loads, from the one with every
// card beside it: every_card.txt, the card file with every card, for
// `load_cards`. Checks that it then has all of them.
//
// Usage: node scripts/ci/card-files.mjs <dir>
//   <dir>: has mtg_engine.js, mtg_engine_bg.wasm and no_cards.wasm, the last
//   built with `--no-default-features` (npm-package.sh), and a package.json
//   that makes the JavaScript a module.
import { readFileSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const dir = resolve(process.argv[2]);
/** An engine of its own: a module loaded under another address has its own memory. */
const engine = async (wasm) => {
  const m = await import(`${pathToFileURL(`${dir}/mtg_engine.js`)}?${wasm}`);
  await m.default({ module_or_path: readFileSync(`${dir}/${wasm}`) });
  return m;
};
const said = (answer) => {
  const value = JSON.parse(answer);
  if (value.error) throw new Error(value.error);
  return value;
};
const same = (what, a, b) => {
  if (a !== b) throw new Error(`with every_card.txt loaded, no_cards.wasm has other ${what}`);
};

const full = await engine("mtg_engine_bg.wasm");
const bare = await engine("no_cards.wasm");
if (bare.has_every_card()) throw new Error("no_cards.wasm has the cards");

const cards = full.every_card();
writeFileSync(`${dir}/every_card.txt`, cards);
said(bare.load_cards(cards));
if (!bare.has_every_card()) throw new Error("every_card.txt lacks cards");
same("cards", bare.card_index(), full.card_index());
same("sets", bare.card_sets(), full.card_sets());
same("display data", bare.card_display(), full.card_display());
