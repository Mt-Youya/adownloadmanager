import assert from "node:assert/strict"
import { createRequire } from "node:module"
import test from "node:test"

const { localVideo, copyVideo } = createRequire(import.meta.url)("./telegram.js")
const src = "https://web.telegram.org/k/stream/123"

test("accepts only local Telegram playback sources", () => {
  assert.ok(localVideo(src))
  assert.ok(localVideo("https://web.telegram.org/a/progressive/123"))
  assert.ok(localVideo("blob:https://web.telegram.org/abc"))
  assert.ok(!localVideo("https://web.telegram.org.example/k/stream/123"))
  assert.ok(!localVideo("https://web.telegram.org/a/settings"))
})

function part(data, range) {
  return new Response(data, { status: 206, headers: { "Content-Type": "video/mp4", "Content-Range": range } })
}

test("follows actual range boundaries and stops at EOF", async (t) => {
  const ranges = []
  t.mock.method(globalThis, "fetch", async (_, options) => {
    ranges.push(options.headers.Range)
    return ranges.length === 1 ? part("ab", "bytes 0-1/3") : part("c", "bytes 2-2/3")
  })
  const chunks = []
  await copyVideo(src, (chunk) => chunks.push(Buffer.from(chunk)))
  assert.equal(Buffer.concat(chunks).toString(), "abc")
  assert.deepEqual(ranges, ["bytes=0-1048575", "bytes=2-1048577"])
})

test("rejects missing, out-of-order and incomplete fragments", async (t) => {
  const fetch = t.mock.method(globalThis, "fetch")
  for (const range of ["", "bytes 1-1/2", "bytes 0-1/2"]) {
    fetch.mock.mockImplementation(async () => part("a", range))
    await assert.rejects(copyVideo(src, assert.fail), /range/)
  }
})

test("cancel aborts a pending read", async (t) => {
  const job = new AbortController()
  t.mock.method(globalThis, "fetch", (_, { signal }) =>
    new Promise((_, reject) => signal.addEventListener("abort", () => reject(signal.reason))),
  )
  const pending = copyVideo(src, assert.fail, job.signal)
  job.abort()
  await assert.rejects(pending, { name: "AbortError" })
})

test("streams whole-file responses and rejects truncated bodies", async (t) => {
  const fetch = t.mock.method(globalThis, "fetch")
  const whole = (length) => new Response("abc", {
    headers: { "Content-Type": "video/mp4", "Content-Length": String(length) },
  })
  fetch.mock.mockImplementation(async () => whole(3))
  const chunks = []
  await copyVideo(src, (part) => chunks.push(Buffer.from(part)))
  assert.equal(Buffer.concat(chunks).toString(), "abc")
  fetch.mock.mockImplementation(async () => whole(4))
  await assert.rejects(copyVideo(src, () => {}), /Incomplete video/)
})

test("player UI hints do not reject readable media, while EME and foreign sources stay excluded", () => {
  const { playable } = createRequire(import.meta.url)("./telegram.js")
  const player = { isConnected: true, currentSrc: src, controlsList: new Set(["nodownload"]) }
  assert.ok(playable(player))
  assert.ok(!playable({ ...player, mediaKeys: {} }))
  assert.ok(!playable({ ...player, currentSrc: "https://example.org/stream/file" }))
})
