# Chrome Web Store listing: copy and paste

## Store listing tab

**Name** (comes from manifest.json): Page Insights (Rust)

**Summary** (from manifest.json):
Word count, reading time, readability and keywords for any page, computed in Rust compiled to WebAssembly.

**Description:**

Click the Page Insights icon on any web page to see, at a glance:

• Word count, sentences and unique words
• Estimated reading time
• Readability score (Flesch reading ease) with a plain-English label
• The page's top 10 keywords

Highlight some text first to analyse just your selection.

Everything runs on your computer: the analysis is written in Rust and compiled
to WebAssembly. Page Insights doesn't collect, store or send any data.

**Category:** Tools
**Language:** English

**Graphic assets:**
- Store icon: `extension/icons/icon128.png`
- Screenshot: `store/screenshot-1280x800.png`
- Small promo tile: `store/promo-tile-440x280.png`

## Privacy practices tab

**Single purpose:**
Shows statistics about the text on the current page (word count, reading time,
readability and keywords) when the user clicks the extension's icon.

**Permission justifications:**
- `activeTab`: reads the current tab's text only when the user clicks the
  extension's icon, so it can be analysed.
- `scripting`: runs a one-line function in the current tab to get its visible
  text (or the user's selection) and return it to the popup.

**Remote code:** No, I am not using remote code. (The WebAssembly module ships
inside the extension package.)

**Data usage:** Tick none of the data types. Then confirm the three
statements: no selling of data, no use unrelated to the single purpose, and no
use for creditworthiness or lending.

**Privacy policy URL:** not required, because no user data is collected.

## Distribution tab

**Visibility:** Unlisted
