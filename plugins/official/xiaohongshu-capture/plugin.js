function clean(raw) {
  return String(raw ?? "")
    .replace(/\s+/g, " ")
    .replace(/[<>:"/\\|?*\x00-\x1f]/g, " ")
    .replace(/\s+/g, " ")
    .replace(/^[.\s]+|[.\s]+$/g, "")
}

function on_capture_enrich(req) {
  const fields = req.fields || {}
  const author = clean(fields.author)
  const note_id = clean(fields.note_id)
  const caption = clean(String(fields.title || req.page_title || "").replace(/\s*[-|–—]?\s*小红书.*$/, ""))
  if (!caption && !note_id) return null
  const title = [author.slice(0, 30), (caption || note_id).slice(0, 50)].filter(Boolean).join(" - ")
  return { filename: title + ".mp4", title, tags: ["xiaohongshu"], metadata: { platform: "xiaohongshu", author, note_id } }
}
