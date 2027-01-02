import assert from "node:assert/strict"
import { readFileSync } from "node:fs"
import { createRequire } from "node:module"
import test from "node:test"
import { runInNewContext } from "node:vm"

const require = createRequire(import.meta.url)
const { currentNote, detectSupportedVideoPage } = require("./document.js")
const { collectFieldsForRule } = require("../media/capture_engine.js")
const { classifyMediaWithSettings } = require("../media/filter.js")

async function enrich(site, ctx) {
  const dir = new URL(`../../../plugins/official/${site}-capture/`, import.meta.url)
  const rule = JSON.parse(readFileSync(new URL("manifest.json", dir))).capture
  const js = readFileSync(new URL("plugin.js", dir), "utf8")
  const enrichHook = runInNewContext(js + "\non_capture_enrich")
  return enrichHook(collectFieldsForRule(rule, ctx))
}

test("selects the URL note and preserves the signed page URL", async () => {
  const pageUrl = "https://www.xiaohongshu.com/explore/abc?xsec_token=test"
  assert.equal(detectSupportedVideoPage(pageUrl).url, pageUrl)
  const note = { noteId: "abc", user: { nickname: "作者" }, title: "标题", secret: "unused" }
  const state = { note: { currentNoteId: "old", noteDetailMap: { abc: { note } } } }
  const admNote = currentNote(state, "/explore/abc")
  assert.deepEqual(admNote, { id: "abc", title: "标题", author: "作者" })
  const result = await enrich("xiaohongshu", { pageUrl, globals: { __INITIAL_STATE__: { admNote } } })
  assert.equal(result.filename, "作者 - 标题.mp4")
  assert.equal(result.metadata.note_id, "abc")
})

test("uses the playing Telegram post for channel pages", async (t) => {
  const pageUrl = "https://t.me/s/news"
  const video = { paused: false, closest: () => ({ dataset: { post: "news/42" } }) }
  globalThis.document = { querySelectorAll: () => [video] }
  t.after(() => delete globalThis.document)
  assert.equal(detectSupportedVideoPage(pageUrl).url, "https://t.me/news/42")
  assert.equal(detectSupportedVideoPage("https://t.me/c/1/2"), null)
  const container = { querySelector: (sel) => ({
    getAttribute: () => "https://t.me/news/42",
    textContent: sel.includes("owner") ? "News" : "Daily",
  }) }
  const result = await enrich("telegram", { pageUrl, activeContext: { container } })
  assert.equal(result.filename, "News - 42 - Daily.mp4")
})

test("identifies extensionless CDN streams without matching lookalikes", () => {
  const kind = (url) => classifyMediaWithSettings(url, "application/octet-stream", "", {}, 2000000)?.kind
  for (const url of ["https://sns.xhscdn.com/stream/xyz", "https://cdn1.cdn-telegram.org/file/x", "https://telesco.pe/video/x"]) {
    assert.equal(kind(url), "mp4")
  }
  assert.equal(kind("https://fake-xhscdn.com/stream/x"), undefined)
})

test("RED feed preserves signed query and extracts the active note ID", async () => {
  const id = "6b1bdd87000000000902c3cb"
  const pageUrl = `https://www.xiaohongshu.com/red_video/${id}?xsec_token=test&xsec_source=pc_dual_feed`
  assert.equal(detectSupportedVideoPage(pageUrl).url, pageUrl.replace("/red_video/", "/explore/"))
  const result = await enrich("xiaohongshu", { pageUrl })
  assert.equal(result.metadata.note_id, id)
})
