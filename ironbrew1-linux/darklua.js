#!/usr/bin/env node
// darklua CLI shim backed by the darklua-wasm npm package.
// The offline sandbox cannot reach GitHub release assets, so the real darklua binary
// could not be downloaded; this reproduces the `darklua process --config <cfg> <in> <out>`
// behaviour that IronBrew1/Program.cs shells out to.
//   npm install darklua-wasm
const fs = require('fs');
const path = require('path');
const dl = require(process.env.DARKLUA_WASM
  || path.join(__dirname, 'node_modules', 'darklua-wasm'));

const argv = process.argv.slice(2);
if (argv[0] !== 'process') {
  console.error('shim: only `process` is supported, got: ' + argv.join(' '));
  process.exit(2);
}
let configPath = null;
const files = [];
for (let i = 1; i < argv.length; i++) {
  const a = argv[i];
  if (a === '--config' || a === '-c') configPath = argv[++i];
  else if (a.startsWith('--config=')) configPath = a.slice('--config='.length);
  else files.push(a);
}
const [inputPath, outputPath] = files.length >= 2
  ? [files[files.length - 2], files[files.length - 1]]
  : [files[0], files[0]];

const cfg = configPath ? JSON.parse(fs.readFileSync(configPath, 'utf8')) : {};
const known = dl.get_all_rule_names();
const wasmCfg = {};
if (cfg.generator) wasmCfg.generator = cfg.generator;
if (Array.isArray(cfg.rules)) {
  wasmCfg.rules = cfg.rules.filter(r =>
    known.includes(typeof r === 'string' ? r : r.rule));
}
const src = fs.readFileSync(inputPath, 'utf8');
fs.writeFileSync(outputPath, dl.process_code(src, wasmCfg));
