// Thin isomorphic SillyTavern Server Plugin adapter for tavernkit (zero business logic).
import { spawn } from 'node:child_process';

let child = null;

export async function init(router) {
  const upstream = process.env.TAVERNKIT_UPSTREAM_URL || 'http://127.0.0.1:18765';
  if (!process.env.TAVERNKIT_UPSTREAM_URL) {
    const bin = process.env.TAVERNKIT_BIN || 'tavernkit';
    const ws = process.env.TAVERNKIT_WORKSPACE || process.cwd();
    child = spawn(bin, ['serve', '--bind', '127.0.0.1:18765', '--workspace', ws], { stdio: 'inherit' });
  }
  router.all('/*', async (req, res) => {
    try {
      const target = `${upstream}${req.originalUrl.replace(/^\/api\/plugins\/tavernkit/, '')}`;
      const initReq = { method: req.method, headers: { 'content-type': 'application/json' } };
      if (!['GET', 'HEAD'].includes(req.method) && req.body) initReq.body = JSON.stringify(req.body);
      const r = await fetch(target, initReq);
      res.status(r.status).type(r.headers.get('content-type') || 'application/json').send(await r.text());
    } catch (err) {
      res.status(502).json({ error: String(err) });
    }
  });
}

export async function exit() {
  if (child) child.kill();
}

export const info = { id: 'tavernkit', name: 'tavernkit', description: 'Isomorphic proxy to tavernkit Rust backend' };
