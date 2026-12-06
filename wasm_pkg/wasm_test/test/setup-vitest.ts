import { readFile } from "node:fs/promises";

import init from "../../pkg";

const wasm = await readFile(new URL("../../pkg/test_data_kit_wasm_bg.wasm", import.meta.url));
await init({ module_or_path: wasm });
