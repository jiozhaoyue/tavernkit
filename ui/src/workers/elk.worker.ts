import ELK from 'elkjs/lib/elk.bundled.js'

interface WorkerReq {
  id: number
  nodes: Array<{ id: string; width: number; height: number }>
  edges: Array<{ id: string; source: string; target: string }>
  direction: 'RIGHT' | 'DOWN'
}

const elk = new ELK()

self.onmessage = async (ev: MessageEvent<WorkerReq>) => {
  const { id, nodes, edges, direction } = ev.data
  try {
    const graph = await elk.layout({
      id: 'root',
      layoutOptions: {
        'elk.algorithm': 'layered',
        'elk.direction': direction,
        'elk.spacing.nodeNode': '36',
        'elk.layered.spacing.nodeNodeBetweenLayers': '72',
      },
      children: nodes.map((n) => ({ id: n.id, width: n.width, height: n.height })),
      edges: edges.map((e) => ({ id: e.id, sources: [e.source], targets: [e.target] })),
    })
    const positions: Record<string, { x: number; y: number }> = {}
    for (const c of graph.children ?? []) {
      positions[c.id] = { x: c.x ?? 0, y: c.y ?? 0 }
    }
    self.postMessage({ id, ok: true, positions })
  } catch (err) {
    self.postMessage({
      id,
      ok: false,
      error: err instanceof Error ? err.message : String(err),
    })
  }
}
