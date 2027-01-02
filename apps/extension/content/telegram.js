// Run in the page so its controlling Service Worker handles the same ranges as the player.
;(() => {
  function localVideo(src) {
    try {
      const url = new URL(src)
      return url.origin === "https://web.telegram.org" &&
        (url.protocol === "blob:" || /^\/(?:[ak]\/)?(?:stream|progressive|download|document)\//.test(url.pathname))
    } catch {
      return false
    }
  }

  async function copyVideo(src, write, signal) {
    if (!localVideo(src)) throw new Error("Unsupported source")
    let offset = 0
    let total
    do {
      const response = await fetch(src, {
        headers: src.startsWith("blob:") ? {} : { Range: `bytes=${offset}-${offset + 1048575}` },
        redirect: "error",
        signal,
      })
      const type = response.headers.get("Content-Type") || ""
      if (!/^(video\/|application\/octet-stream)/i.test(type)) throw new Error("Invalid video type")
      if (response.status === 200 && offset === 0 && response.body) {
        const length = Number(response.headers.get("Content-Length"))
        const reader = response.body.getReader()
        for (;;) {
          const { done, value } = await reader.read()
          if (done) break
          offset += value.byteLength
          await write(value, offset, length)
        }
        if (!offset || (length && length !== offset)) throw new Error("Incomplete video")
        return
      }
      const range = response.headers.get("Content-Range")?.match(/^bytes (\d+)-(\d+)\/(\d+)$/i)
      if (response.status !== 206 || !range) throw new Error("Missing range")
      const [start, end, size] = range.slice(1).map(Number)
      if (!Number.isSafeInteger(size) || start !== offset || end < start || end >= size || (total && total !== size)) {
        throw new Error("Inconsistent range")
      }
      total = size
      const chunk = await response.arrayBuffer()
      if (chunk.byteLength !== end - start + 1) throw new Error("Incomplete range")
      offset = end + 1
      await write(chunk, offset, total)
    } while (offset < total)
  }

  function playable(video) {
    // controlsList describes native player controls, not whether a readable media resource exists.
    return video.isConnected && !video.mediaKeys && localVideo(video.currentSrc)
  }

  if (typeof window === "undefined") {
    module.exports = { localVideo, copyVideo, playable }
    return
  }

  const button = document.createElement("button")
  button.type = "button"
  button.style.cssText = "position:fixed;right:20px;bottom:86px;z-index:2147483647;padding:9px 14px;border-radius:16px;background:#1677bd;color:white;cursor:pointer"
  const zh = navigator.language.startsWith("zh")
  const idle = zh ? "ADM 保存视频" : "ADM Save video"
  let active
  let job
  let activeSrc
  function bindPlayer({ target }) {
    if (job || !(target instanceof HTMLVideoElement) || target.paused) return
    if (target.clientWidth < 120 || target.clientHeight < 60) return
    const viewer = target.closest('[role="dialog"][aria-modal="true"], .media-viewer-whole')
    if (!viewer && active?.isConnected && active.closest('[aria-modal="true"]')) return
    const parent = viewer || document.body
    if (active === target && activeSrc === target.currentSrc && button.parentNode === parent) return
    if (!playable(target)) {
      if (viewer || active === target) button.remove()
      return
    }
    const rect = target.getBoundingClientRect()
    if (rect.bottom <= 0 || rect.top >= innerHeight || rect.left >= innerWidth || rect.right <= 0) return
    active = target
    activeSrc = target.currentSrc
    button.textContent = idle
    parent.append(button)
  }
  // A playing preview can move into a modal without another playing event.
  document.addEventListener("playing", bindPlayer, true)
  document.addEventListener("timeupdate", bindPlayer, true)

  // Telegram closes its media viewer on outside clicks. Keep this interaction inside the player.
  for (const type of ["pointerdown", "pointerup", "mousedown", "mouseup", "click"]) {
    window.addEventListener(type, (event) => {
      if (event.target !== button || !event.isTrusted) return
      event.stopImmediatePropagation()
      if (type === "click") save(event)
    }, true)
  }

  async function save(event) {
    event.preventDefault()
    if (job) return job.abort()
    if (!active || active.currentSrc !== activeSrc || !playable(active)) return button.remove()
    const rect = active.getBoundingClientRect()
    if (!rect.width || !rect.height || rect.bottom <= 0 || rect.top >= innerHeight) return button.remove()
    const src = active.currentSrc
    const name = `Telegram-${Date.now()}.mp4`
    job = new AbortController()
    const cancel = zh ? "取消" : "Cancel"
    button.textContent = cancel
    let file
    try {
      if (window.showSaveFilePicker) {
        const handle = await window.showSaveFilePicker({ suggestedName: name })
        file = await handle.createWritable()
      }
      const parts = []
      await copyVideo(src, async (chunk, done, total) => {
        if (file) await file.write(chunk)
        else {
          if (Math.max(total || 0, done) > 512 * 1024 * 1024) throw new Error("Too large")
          parts.push(chunk)
        }
        button.textContent = `${cancel} · ${total ? Math.floor(done * 100 / total) + "%" : Math.floor(done / 1048576) + " MB"}`
      }, job.signal)
      job.signal.throwIfAborted()
      if (file) await file.close()
      else {
        const link = document.createElement("a")
        link.href = URL.createObjectURL(new Blob(parts, { type: "video/mp4" }))
        link.download = name
        link.click()
        setTimeout(() => URL.revokeObjectURL(link.href), 60000)
      }
      button.textContent = zh ? "已保存 · 再次保存" : "Saved · Save again"
    } catch (error) {
      const cancelled = job.signal.aborted || error.name === "AbortError"
      job.abort()
      await file?.abort().catch(() => {})
      button.textContent = cancelled ? idle :
        error.message === "Too large" ? (zh ? "请使用支持流式保存的浏览器" : "Streaming save required") :
          (zh ? "保存失败，点击重试" : "Save failed, retry")
    } finally {
      job = null
    }
  }
})()
