// Popup logic: grab the page's text, hand it to the Rust/WebAssembly core,
// and show the results. All the analysis happens in Rust
// (page-insights-core/src/lib.rs); this file only moves bytes and draws.

const $ = (id) => document.getElementById(id);
const nf = new Intl.NumberFormat();

let corePromise = null;

/** Load and instantiate page_insights.wasm once. */
function loadCore() {
  if (!corePromise) {
    corePromise = (async () => {
      const response = await fetch(chrome.runtime.getURL("page_insights.wasm"));
      if (!response.ok) {
        throw new Error(
          "page_insights.wasm is missing. Run build.bat (Windows) or build.sh, then reload the extension."
        );
      }
      const { instance } = await WebAssembly.instantiate(await response.arrayBuffer(), {});
      return instance.exports;
    })();
  }
  return corePromise;
}

/** Copy text into WebAssembly memory, run the Rust analysis, read back JSON. */
function analyzeWithRust(core, text) {
  const bytes = new TextEncoder().encode(text);
  const ptr = core.alloc_bytes(bytes.length) >>> 0;
  try {
    // Make the view *after* allocating: memory may have grown.
    new Uint8Array(core.memory.buffer, ptr, bytes.length).set(bytes);
    const outPtr = core.analyze_text(ptr, bytes.length) >>> 0;
    const outLen = core.result_len() >>> 0;
    const json = new TextDecoder().decode(new Uint8Array(core.memory.buffer, outPtr, outLen));
    return JSON.parse(json);
  } finally {
    core.free_bytes(ptr, bytes.length);
  }
}

/** Selected text if there is any, otherwise the whole page's visible text. */
async function getPageText() {
  const [tab] = await chrome.tabs.query({ active: true, currentWindow: true });
  if (!tab || tab.id === undefined) throw new Error("No active tab found.");

  let injection;
  try {
    [injection] = await chrome.scripting.executeScript({
      target: { tabId: tab.id },
      func: () => {
        const selection = String(window.getSelection() || "").trim();
        if (selection) return { text: selection, source: "selection" };
        return { text: document.body ? document.body.innerText : "", source: "page" };
      },
    });
  } catch (err) {
    throw new Error(
      "Chrome doesn't let extensions read this page (for example chrome:// pages or the Web Store). Try it on a normal website."
    );
  }
  return { ...injection.result, title: tab.title || "" };
}

function formatReadingTime(minutes) {
  if (minutes < 1) return "< 1 min";
  if (minutes < 60) return `${Math.round(minutes)} min`;
  const h = Math.floor(minutes / 60);
  const m = Math.round(minutes % 60);
  return m ? `${h} h ${m} min` : `${h} h`;
}

function render(result, page, elapsedMs) {
  $("page-title").textContent = page.title;
  const badge = $("source");
  badge.textContent = page.source === "selection" ? "Selection" : "Whole page";
  badge.hidden = false;

  $("words").textContent = nf.format(result.words);
  $("reading").textContent = formatReadingTime(result.reading_minutes);
  $("sentences").textContent = nf.format(result.sentences);
  $("unique").textContent = nf.format(result.unique_words);

  const score = Math.max(0, Math.min(100, result.flesch));
  $("flesch").textContent = result.words ? Math.round(score) : "–";
  $("readability-label").textContent = result.readability;
  $("meter-fill").style.width = `${result.words ? score : 0}%`;

  const list = $("keywords");
  list.replaceChildren();
  if (result.top_words.length === 0) {
    const li = document.createElement("li");
    li.className = "empty";
    li.textContent = "Not enough text for keywords.";
    list.append(li);
  }
  for (const { word, count } of result.top_words) {
    const li = document.createElement("li");
    const label = document.createElement("span");
    label.textContent = word;
    const badgeCount = document.createElement("span");
    badgeCount.className = "count";
    badgeCount.textContent = nf.format(count);
    li.append(label, badgeCount);
    list.append(li);
  }

  $("timing").textContent = `Analysed in Rust → WebAssembly · ${elapsedMs.toFixed(1)} ms`;
  $("status").hidden = true;
  $("results").hidden = false;
}

function showError(message) {
  const status = $("status");
  status.textContent = message;
  status.classList.add("error");
  status.hidden = false;
  $("results").hidden = true;
}

async function run() {
  $("status").textContent = "Reading the page…";
  $("status").classList.remove("error");
  $("status").hidden = false;
  try {
    const [core, page] = await Promise.all([loadCore(), getPageText()]);
    const start = performance.now();
    const result = analyzeWithRust(core, page.text);
    render(result, page, performance.now() - start);
  } catch (err) {
    console.error(err);
    showError(err.message || String(err));
  }
}

$("refresh").addEventListener("click", run);
run();
