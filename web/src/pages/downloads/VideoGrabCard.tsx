/**
 * 视频站抓取卡片：贴视频页 URL → POST /api/v1/grab → yt-dlp 解析 → 直链进下载队列。
 *
 * v1：YouTube / Bilibili 等 yt-dlp 支持站点；单视频，不做批量/播放列表/DRM。
 * 同源 fetch（agent 本机 17800），无需鉴权（本机使用）。
 */
import { useState } from 'react'
import { useT } from '../../i18n'

interface GrabResult {
  taskId?: string
  title?: string
  error?: string
}

export function VideoGrabCard() {
  const t = useT()
  const [url, setUrl] = useState('')
  const [busy, setBusy] = useState(false)
  const [result, setResult] = useState<GrabResult | null>(null)

  const grab = async () => {
    if (!url.trim() || busy) return
    setBusy(true)
    setResult(null)
    try {
      const res = await fetch('/api/v1/grab', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ url: url.trim() }),
      })
      const data = (await res.json()) as GrabResult
      if (!res.ok || data.error) {
        setResult({ error: data.error ?? `HTTP ${res.status}` })
      } else {
        setResult({ taskId: data.taskId, title: data.title })
      }
    } catch (e) {
      setResult({ error: String(e) })
    } finally {
      setBusy(false)
    }
  }

  return (
    <div className="fixed bottom-4 right-4 z-40 flex w-80 max-w-[90vw] flex-col gap-2 rounded-lg border border-hairline bg-card p-3 shadow-lg">
      <div className="text-xs font-medium text-muted-foreground">{t('videoGrabTitle')}</div>
      <div className="flex gap-2">
        <input
          value={url}
          onChange={(e) => setUrl(e.target.value)}
          onKeyDown={(e) => e.key === 'Enter' && grab()}
          placeholder={t('videoGrabPlaceholder')}
          className="min-w-0 flex-1 rounded border border-input bg-background px-2 py-1 text-xs"
        />
        <button
          onClick={grab}
          disabled={busy || !url.trim()}
          className="shrink-0 rounded bg-primary px-3 py-1 text-xs text-primary-foreground disabled:opacity-50"
        >
          {busy ? t('videoGrabBusy') : t('videoGrabButton')}
        </button>
      </div>
      {result?.error && (
        <div className="rounded bg-destructive/10 px-2 py-1 text-xs text-destructive">
          {result.error}
        </div>
      )}
      {result?.taskId && (
        <div className="rounded bg-emerald-500/10 px-2 py-1 text-xs text-emerald-600 dark:text-emerald-400">
          {t('videoGrabDone', { title: result.title ?? '', id: result.taskId })}
        </div>
      )}
    </div>
  )
}
