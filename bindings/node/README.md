# Node / TypeScript binding — implemented (raw WASM)

`lib/index.js` loads `statementkit_c.wasm` — the C ABI crate compiled with
`cargo build --release -p statementkit-c --target wasm32-unknown-unknown`
(see `package.json` `build:wasm`; a `wasm/` copy ships in the npm package)
— and marshals strings through linear memory via the `sk_wasm_alloc` /
`sk_wasm_free` exports. Zero npm dependencies, zero native toolchain.

```js
import { ready, version } from "statementkit";
await ready();
await version();   // "0.7.0"
```

Streaming session over named targets (ticker selection optional):

```js
import { readFile } from "node:fs/promises";
import { openSession } from "statementkit";
const s = await openSession(["income", "trades"], ["ABC"]);
s.feed(new Uint8Array(await readFile("statement.csv")));
s.endFile();
const text = s.report(); // compact JSON; parse with a lossless reader
s.close();
```

`lib/index.d.ts` carries the TypeScript types; hand-written while the
API is small, codegen (wasm-bindgen) arrives with a bigger surface.
Errors are the `StatementKitError` subclasses; WASM traps (possible only
under `panic=abort`, the wasm target's only mode) surface as `PanicError`.

Test: `node --test test/stream.test.js` (shared vectors).
