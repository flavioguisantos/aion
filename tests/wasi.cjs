// Only for AION's trusted portability fixture in the isolated Linux environment.
const { readFileSync } = require("node:fs");
const { WASI } = require("node:wasi");
const [file, ...args] = process.argv.slice(2);
const wasi = new WASI({
    version: "preview1", args: ["cart", ...args], env: {}, preopens: {}, returnOnExit: true
});
const moduleBytes = readFileSync(file);
const instance = new WebAssembly.Instance(new WebAssembly.Module(moduleBytes), {
    wasi_snapshot_preview1: wasi.wasiImport
});
process.exitCode = wasi.start(instance);
