# WEB-01 local feasibility prototype

[Français](README.md)

The prototype serves a static page on loopback. After explicit selection it opens only the documented GAIA RFCOMM service. Rust requests model, firmware and battery in that order. The sequence stops unless the model and firmware match MOMENTUM 5 6.21.5.

## Build and open the page

From the repository root, use the pinned Rust toolchain, Node.js 22.12+ or 20.19+ compatible with Vite 8, and wasm-bindgen-cli 0.2.130.

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked
cargo build --manifest-path crates/momentum-web/Cargo.toml --locked --target wasm32-unknown-unknown --release
wasm-bindgen crates/momentum-web/target/wasm32-unknown-unknown/release/momentum_web.wasm --target web --out-dir web-01/pkg
cd web-01
npm ci
npm run build
npm run preview
```

Open http://127.0.0.1:4173/. Adjust the wasm-bindgen input path if you use a custom Cargo target directory. Install tools and dependencies before the test. Once built, the page loads its resources from the local server.

## Replay the vectors

Download the [public vector file](https://github.com/jarek102/ohr/blob/b0344e1053f096d542aec727320a7247eebded6b/vectors/framing.json) separately. SHA-256: 52d5de18d9f55bc03a1ddfb19114d9a4340ae10a7fd570bef0b48114ae12c8f0. The vecteurs feature exposes a test entry point and is excluded from the page build.

```sh
cargo run --manifest-path crates/momentum-web/Cargo.toml --locked --features vecteurs --example vecteurs -- framing.json
cargo build --manifest-path crates/momentum-web/Cargo.toml --locked --target wasm32-unknown-unknown --release --features vecteurs
wasm-bindgen crates/momentum-web/target/wasm32-unknown-unknown/release/momentum_web.wasm --target web --out-dir web-01/pkg-vecteurs
node web-01/compare-vectors.mjs framing.json
```

Both outputs must match. The file contains 19 framing and stream vectors, plus four outside this check. The historical native CLI comparator can read the same file.

## Check on the headset

1. Confirm existing pairing in Windows 11 on the Samsung. Record the model, firmware and battery using the native UI or `ctl --service-requis --json etat`. Keep the JSON on the machine.
2. Close the client. If the daemon still owns the port, use the approved shutdown procedure. Open the local page in Edge and click **Sélectionner le casque** (Select headset). Record only the chooser outcome, generic model, firmware and percentage.
3. Compare with the native reading taken close in time with the cable and playback in the same state. Record any difference. Once the page reports **Port fermé** (Port closed), reopen the native client and verify that readings work again.
4. Repeat with the chooser cancelled, permission denied, the native daemon holding the port and two tabs on the same origin. Verify that the page leaves the daemon running and that a second tab cannot start another session.
5. In separate runs, power off the headset, disconnect Bluetooth, suspend the PC or close the tab. Record the error, reopening from a new session and any port that remains occupied.
6. Repeat with Vivaldi, then Chrome if installed. On Bazzite, record the browser version and whether it runs as a native package or Flatpak. Keep sandbox permissions in place and keep chooser captures and identifiers private.

## Design and privacy

The Rust core supplies framing, stream processing and reply interpretation. The standalone crate binds no browser transport. The native BlueZ and Windows dependencies are conditional on their platforms. The adapter avoids both the synchronous client and its native clock calls. It fixes the language before interpreting a reply and avoids reading system preferences. TypeScript uses Web Serial and browser timeouts.

Only one request can be pending. A reply from another vendor, a notification or a different identifier leaves the sequence unchanged. Closing cancels the input stream, releases the locks and closes the port. The browser determines how long an in-progress open or close may take. Check actual port availability after closing a tab or suspending.

A CSP limits resources to the local origin. There is no service worker, application backend, third-party request, stored diagnostic or value in a URL. The model label is generic. Firmware and battery percentage are the only displayed read values. There is no frame or address log, hexadecimal input field or path for issuing other commands.

[Web Serial](https://wicg.github.io/serial/) · [Chrome RFCOMM](https://developer.chrome.com/blog/serial-over-bluetooth/) · [wasm-bindgen](https://github.com/wasm-bindgen/wasm-bindgen) · [Vite](https://vite.dev/guide/static-deploy) · [Architecture reference](https://github.com/xndbogdan/sennheiser-control/blob/main/web/README.md)
