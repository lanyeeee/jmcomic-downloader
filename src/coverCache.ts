import { commands } from './bindings.ts'

/** 命中缓存：封面文件不会被频繁改写，读到一次就一直用（数据本身已含 base64）。 */
const HIT_TTL = Number.POSITIVE_INFINITY
/** 未命中缓存：给新下载的漫画一个 15s 的重新探测窗口，避免每次重渲染都跨 IPC 读盘。 */
const MISS_TTL = 15_000

type CacheEntry = { src: string | null; at: number }

const cache = new Map<string, CacheEntry>()
const inflight = new Map<string, Promise<string | null>>()

/** 把本地 `cover.jpg` 读成可直接给 `<img>` 用的 data URL；任何失败都返回 null。 */
export async function getLocalCover(comicDownloadDir: string): Promise<string | null> {
  const now = Date.now()
  const cached = cache.get(comicDownloadDir)
  if (cached !== undefined) {
    const ttl = cached.src === null ? MISS_TTL : HIT_TTL
    if (now - cached.at < ttl) {
      return cached.src
    }
  }

  const pending = inflight.get(comicDownloadDir)
  if (pending !== undefined) {
    return pending
  }

  const request = (async () => {
    try {
      const result = await commands.getComicCover(comicDownloadDir)
      if (result.status === 'error' || result.data === null) {
        cache.set(comicDownloadDir, { src: null, at: Date.now() })
        return null
      }
      const src = `data:${result.data.mime};base64,${result.data.base64}`
      cache.set(comicDownloadDir, { src, at: Date.now() })
      return src
    } catch (error) {
      console.error('读取本地封面失败', error)
      cache.set(comicDownloadDir, { src: null, at: Date.now() })
      return null
    } finally {
      inflight.delete(comicDownloadDir)
    }
  })()

  inflight.set(comicDownloadDir, request)
  return request
}

/** 下载完成后可调用，让新落盘的封面尽快出现。 */
export function clearCoverCache(comicDownloadDir?: string) {
  if (comicDownloadDir === undefined) {
    cache.clear()
    return
  }
  cache.delete(comicDownloadDir)
}
