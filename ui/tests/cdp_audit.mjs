// Multi-viewport headless Chromium CDP geometry & visual audit for tavernkit/ui.
// Runs against a temporary fixture workspace served by the real tavernkit binary.
import { spawn } from 'node:child_process'
import fs from 'node:fs'
import net from 'node:net'
import os from 'node:os'
import path from 'node:path'

const ROOT = path.resolve(import.meta.dirname, '..')
const REPO_ROOT = path.resolve(ROOT, '..')
const OUT_DIR = path.join(ROOT, 'tests', 'ui_audit')
const VIEWPORTS = [
  { name: 'desktop-1440', width: 1440, height: 900 },
  { name: 'laptop-1280', width: 1280, height: 720 },
  { name: 'tablet-1024', width: 1024, height: 768 },
  { name: 'tablet-768', width: 768, height: 1024 },
  { name: 'mobile-390', width: 390, height: 844 },
]

function findChrome() {
  for (const bin of ['chromium', 'chromium-browser', 'google-chrome', 'google-chrome-stable']) {
    for (const dir of (process.env.PATH || '').split(path.delimiter)) {
      const full = path.join(dir, bin)
      if (fs.existsSync(full)) return full
    }
  }
  return null
}

function getFreePort() {
  return new Promise((resolve, reject) => {
    const srv = net.createServer()
    srv.listen(0, '127.0.0.1', () => {
      const addr = srv.address()
      const port = typeof addr === 'object' && addr ? addr.port : 0
      srv.close(() => resolve(port))
    })
    srv.on('error', reject)
  })
}

async function waitForHttp(url, timeoutMs = 10000) {
  const start = Date.now()
  while (Date.now() - start < timeoutMs) {
    try {
      const r = await fetch(url)
      if (r.ok) return
    } catch {
      // retry shortly
    }
    await new Promise((r) => setTimeout(r, 150))
  }
  throw new Error(`Timed out waiting for ${url}`)
}

function makeFixture() {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'tavernkit-cdp-'))
  const proj = path.join(dir, 'Lorebooks', 'sample_work')
  fs.mkdirSync(path.join(proj, 'entities', 'characters', 'hero'), { recursive: true })
  fs.mkdirSync(path.join(proj, 'entities', 'characters', 'rival'), { recursive: true })
  fs.mkdirSync(path.join(proj, 'entities', 'locations', 'studio'), { recursive: true })
  fs.mkdirSync(path.join(proj, 'entities', 'events', 'arc_01'), { recursive: true })
  fs.mkdirSync(path.join(proj, 'branches'), { recursive: true })
  fs.mkdirSync(path.join(proj, 'originals'), { recursive: true })
  fs.mkdirSync(path.join(dir, 'datasets'), { recursive: true })

  fs.writeFileSync(
    path.join(dir, 'workspace.yaml'),
    `workspace: demo\nnodes:\n  - id: sample_work\n    path: Lorebooks/sample_work\n    kind: work\n    rating: sfw\n  - id: shared_base\n    path: Lorebooks/shared_base\n    kind: shared\n    rating: sfw\n`,
  )
  fs.writeFileSync(path.join(proj, 'project.yaml'), 'id: sample_work\nname: Sample Work\nkind: work\nrating: sfw\n')
  fs.writeFileSync(path.join(proj, 'branches', 'main.yaml'), 'description: Main branch\nstack:\n  - base\n')
  fs.writeFileSync(path.join(proj, 'entities', 'characters', 'hero', 'base.yaml'), 'name: Hero Alpha\nrole: Lead\n')
  fs.writeFileSync(path.join(proj, 'entities', 'characters', 'rival', 'base.yaml'), 'name: Rival Beta\nrole: Support\n')
  fs.writeFileSync(path.join(proj, 'entities', 'locations', 'studio', 'base.yaml'), 'name: North Studio\nkind: venue\n')
  fs.writeFileSync(path.join(proj, 'entities', 'events', 'arc_01', 'base.yaml'), 'name: First Rehearsal\nreferences:\n  - hero\n  - studio\n')
  fs.writeFileSync(path.join(proj, 'originals', 'draft.md'), '# Read-only manuscript\n')
  fs.writeFileSync(
    path.join(dir, 'datasets', 'coverage_sample.json'),
    JSON.stringify({
      paradigm_freeze_active: true,
      channels: [
        { channel_id: 'ch-1', name: 'Plugins', category: 'extension', coverage_pct: 48.2, count: 147, status: 'pending' },
        { channel_id: 'ch-2', name: 'Worldbooks', category: 'lore', coverage_pct: 61.5, count: 114, status: 'unverified' },
        { channel_id: 'ch-3', name: 'Themes', category: 'ui', coverage_pct: 84.0, count: 72, status: 'ok' },
      ],
    }),
  )
  return dir
}

class CdpClient {
  constructor(wsUrl) {
    this.ws = new WebSocket(wsUrl)
    this.nextId = 1
    this.pending = new Map()
    this.consoleErrors = []
    this.ws.addEventListener('message', (ev) => {
      const msg = JSON.parse(String(ev.data))
      if (msg.id && this.pending.has(msg.id)) {
        const { resolve, reject } = this.pending.get(msg.id)
        this.pending.delete(msg.id)
        if (msg.error) reject(new Error(msg.error.message))
        else resolve(msg.result)
      } else if (msg.method === 'Runtime.exceptionThrown') {
        this.consoleErrors.push(msg.params.exceptionDetails?.text || 'Runtime exception')
      } else if (msg.method === 'Log.entryAdded' && msg.params.entry?.level === 'error') {
        const entry = msg.params.entry
        this.consoleErrors.push(`${entry.text}${entry.url ? ` [${entry.url}]` : ''}`)
      }
    })
  }
  ready() {
    return new Promise((resolve, reject) => {
      this.ws.addEventListener('open', () => resolve())
      this.ws.addEventListener('error', reject)
    })
  }
  send(method, params = {}) {
    const id = this.nextId++
    return new Promise((resolve, reject) => {
      this.pending.set(id, { resolve, reject })
      this.ws.send(JSON.stringify({ id, method, params }))
    })
  }
  close() {
    this.ws.close()
  }
}

async function main() {
  const chromeBin = findChrome()
  if (!chromeBin) throw new Error('No Chromium/Chrome binary found in PATH')
  const tkBin = path.join(REPO_ROOT, 'target', 'release', 'tavernkit')
  if (!fs.existsSync(tkBin)) throw new Error(`Missing release binary: ${tkBin}`)

  fs.mkdirSync(OUT_DIR, { recursive: true })
  const fixtureDir = makeFixture()
  const chromeProfDir = fs.mkdtempSync(path.join(os.tmpdir(), 'tavernkit-chrome-'))
  const apiPort = await getFreePort()
  const cdpPort = await getFreePort()

  const server = spawn(
    tkBin,
    [
      'serve',
      '--bind', `127.0.0.1:${apiPort}`,
      '--workspace', fixtureDir,
      '--datasets-dir', path.join(fixtureDir, 'datasets'),
      '--ui-dist', path.join(ROOT, 'dist'),
    ],
    { stdio: 'ignore' },
  )
  const chrome = spawn(
    chromeBin,
    [
      '--headless=new',
      '--no-sandbox',
      '--disable-gpu',
      `--remote-debugging-port=${cdpPort}`,
      `--user-data-dir=${chromeProfDir}`,
      'about:blank',
    ],
    { stdio: 'ignore' },
  )

  try {
    await waitForHttp(`http://127.0.0.1:${apiPort}/api/v1/health`)
    await waitForHttp(`http://127.0.0.1:${cdpPort}/json/version`)
    const listRes = await fetch(`http://127.0.0.1:${cdpPort}/json/list`)
    const pages = await listRes.json()
    const target = pages.find((p) => p.type === 'page')
    if (!target) throw new Error('No page target found in headless Chromium')

    const cdp = new CdpClient(target.webSocketDebuggerUrl)
    await cdp.ready()
    await cdp.send('Page.enable')
    await cdp.send('Runtime.enable')
    await cdp.send('Log.enable')

    const report = { viewports: [], consoleErrors: [] }
    const views = [
      { key: 'entities', url: `http://127.0.0.1:${apiPort}/#/?tab=entities` },
      { key: 'datasets', url: `http://127.0.0.1:${apiPort}/#/?tab=datasets` },
      { key: 'files', url: `http://127.0.0.1:${apiPort}/#/?tab=files` },
    ]

    for (const vp of VIEWPORTS) {
      await cdp.send('Emulation.setDeviceMetricsOverride', {
        width: vp.width,
        height: vp.height,
        deviceScaleFactor: 1,
        mobile: vp.width <= 480,
      })
      for (const v of views) {
        if (vp.width === 1280 && v.key === 'datasets') continue
        if (vp.width === 768 && v.key === 'datasets') continue
        await cdp.send('Page.navigate', { url: v.url })
        await new Promise((r) => setTimeout(r, 700))
        const evalRes = await cdp.send('Runtime.evaluate', {
          returnByValue: true,
          expression: `(() => {
            const doc = document.documentElement;
            const header = document.querySelector('header');
            return {
              scrollWidth: doc.scrollWidth,
              clientWidth: doc.clientWidth,
              overflowX: doc.scrollWidth > doc.clientWidth + 1,
              headerHeight: header ? Math.round(header.getBoundingClientRect().height) : 0,
              bodyTextLen: document.body.innerText.trim().length,
            };
          })()`,
        })
        const metrics = evalRes.result.value
        const shot = await cdp.send('Page.captureScreenshot', { format: 'png' })
        const file = path.join(OUT_DIR, `${vp.name}-${v.key}.png`)
        fs.writeFileSync(file, Buffer.from(shot.data, 'base64'))
        report.viewports.push({ name: vp.name, view: v.key, width: vp.width, height: vp.height, ...metrics, screenshot: path.relative(ROOT, file).replace(/\\/g, '/') })
      }
    }

    report.consoleErrors = cdp.consoleErrors
    fs.writeFileSync(path.join(OUT_DIR, 'report.json'), JSON.stringify(report, null, 2))
    console.log(JSON.stringify(report, null, 2))
    cdp.close()

    const bad = report.viewports.filter((v) => v.overflowX || v.headerHeight > 52 || v.bodyTextLen < 10)
    if (bad.length || report.consoleErrors.length) {
      process.exitCode = 1
    }
  } finally {
    const waitExit = (proc) =>
      proc.exitCode !== null
        ? Promise.resolve()
        : new Promise((resolve) => proc.once('exit', () => resolve()))
    server.kill('SIGTERM')
    chrome.kill('SIGTERM')
    await Promise.all([waitExit(server), waitExit(chrome)])
    fs.rmSync(fixtureDir, { recursive: true, force: true, maxRetries: 5, retryDelay: 100 })
    try {
      fs.rmSync(chromeProfDir, { recursive: true, force: true, maxRetries: 5, retryDelay: 100 })
    } catch {
      // Chromium helper may still exit asynchronously after SIGTERM on tmpdir
    }
  }
}

main().catch((err) => {
  console.error(err)
  process.exit(1)
})
