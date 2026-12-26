import { readFile } from "node:fs/promises";
import init, { compare_vectors } from "./pkg-vecteurs/momentum_web.js";

const path = process.argv[2];
if (!path) throw new Error("Fichier de vecteurs requis.");
const wasm = await readFile(new URL("./pkg-vecteurs/momentum_web_bg.wasm", import.meta.url));
await init({ module_or_path: wasm });
console.log(compare_vectors(await readFile(path, "utf8")));
