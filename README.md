# Page Insights — a Chrome extension written in Rust

Click the toolbar icon on any web page and get:

- word count, sentences and unique words
- estimated reading time
- a readability score (Flesch reading ease) with a plain-English label
- the page's top 10 keywords

Select some text first and it analyses just your selection.

All of the analysis is Rust, compiled to WebAssembly and run inside Chrome.
The JavaScript only fetches the page text and draws the popup.

## Folder layout

```
rust-chrome-extension/
├── build.bat                 ← double-click on Windows to build
├── build.sh                  ← same, for macOS / Linux
├── .github/workflows/        ← GitHub builds and publishes releases
├── store/                    ← Chrome Web Store listing text and images
├── page-insights-core/       ← the Rust code
│   ├── Cargo.toml
│   └── src/lib.rs            ← word counting, readability, keywords + tests
└── extension/                ← the folder you load into Chrome
    ├── manifest.json         ← Manifest V3
    ├── popup.html / .css / .js
    ├── icons/
    └── page_insights.wasm    ← created by the build script
```

## Build and install (Windows)

1. **Install Rust** (one time): download and run `rustup-init.exe` from
   <https://rustup.rs>. Accept the defaults. If it offers to install the
   Visual Studio C++ build tools, say yes. Afterwards, close and reopen
   any terminal windows.
2. **Build:** double-click `build.bat`. It adds Rust's WebAssembly target,
   compiles the Rust code and copies `page_insights.wasm` into `extension\`.
3. **Load into Chrome:**
   1. Open `chrome://extensions`
   2. Turn on **Developer mode** (top right)
   3. Click **Load unpacked** and pick the `extension` folder
   4. Pin "Page Insights (Rust)" from the puzzle-piece menu and click it on any page

## Automatic updates (Chrome Web Store)

Chrome only updates an extension by itself if it comes from the Chrome Web
Store. Unpacked extensions never update. So the plan is to publish it there as
**Unlisted**: it won't show up in searches, and only people with the link can
install it.

**One-time setup:**

1. **Developer account:** sign up at
   <https://chrome.google.com/webstore/devconsole>. Google charges a one-time
   US$5 registration fee.
2. **Get the built extension:** push this project to GitHub and create a
   release by pushing a tag (`git tag v0.1.0` then `git push origin v0.1.0`).
   GitHub Actions compiles the Rust to WebAssembly and attaches
   `page-insights-extension.zip` to the release, so you don't need Rust
   installed for this.
3. **First upload:** in the developer dashboard, click **New item**, upload
   that zip, and fill in the listing. Everything to paste is in
   `store/LISTING.md`, and the screenshot and promo tile are in `store/`. Set
   **Visibility** to **Unlisted**, then **Submit for review**. Reviews usually
   take a few days.
4. **Install it** from the store link once it's approved. Remove the unpacked
   copy from `chrome://extensions` so you don't have two.

**From then on, Chrome updates it by itself.** To release a new version,
push a new tag (e.g. `v0.2.0`). GitHub builds it, and if you've added the
store secrets below, it uploads straight to the Web Store too. Without the
secrets, upload the zip from the release yourself, under **Package → Upload
new package**.

**Optional: hands-free publishing.** Add these as repository secrets (GitHub →
Settings → Secrets and variables → Actions):

| Secret | Where it comes from |
| --- | --- |
| `EXTENSION_ID` | The item's ID in the developer dashboard |
| `PUBLISHER_ID` | Your publisher ID, in the dashboard's Account section |
| `CWS_CLIENT_ID`, `CWS_CLIENT_SECRET`, `CWS_REFRESH_TOKEN` | Follow <https://github.com/fregante/chrome-webstore-upload-keys> |

## Making changes

- **Rust logic:** edit `page-insights-core/src/lib.rs`, run `build.bat`
  again, then press the reload arrow on the extension's card in
  `chrome://extensions`.
- **Run the Rust tests:** `cd page-insights-core` then `cargo test`.
- **Popup look:** edit `extension/popup.html` / `popup.css`. Just reload the
  extension; you don't need to rebuild.

## How Rust and Chrome talk

The Rust crate has no dependencies and exports four plain functions:

| Export | What it does |
| --- | --- |
| `alloc_bytes(len)` | reserves memory for JavaScript to write the page text into |
| `analyze_text(ptr, len)` | runs the analysis, returns a pointer to a JSON result |
| `result_len()` | length of that JSON |
| `free_bytes(ptr, len)` | frees the input memory |

`popup.js` encodes the text as UTF-8, copies it into WebAssembly memory,
calls `analyze_text`, and decodes the JSON. `manifest.json` allows
`'wasm-unsafe-eval'` in its content security policy, which Manifest V3 requires
for WebAssembly.

If you later want Rust to touch the DOM or Chrome APIs directly, the next step
is [`wasm-bindgen`](https://rustwasm.github.io/docs/wasm-bindgen/) with
`wasm-pack build --target web`.

## Permissions

- `activeTab`: read the current tab only when you click the icon
- `scripting`: run the one-line snippet that collects the page's visible text

Nothing is sent anywhere. Everything runs locally in the popup.
