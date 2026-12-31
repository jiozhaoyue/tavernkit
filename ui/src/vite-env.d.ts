/// <reference types="vite/client" />

declare module 'elkjs/lib/elk.bundled.js' {
  interface ElkNode {
    id: string
    x?: number
    y?: number
    width?: number
    height?: number
    children?: ElkNode[]
    edges?: Array<{ id: string; sources: string[]; targets: string[] }>
    layoutOptions?: Record<string, string>
  }
  export default class ELK {
    layout(graph: ElkNode): Promise<ElkNode>
  }
}

declare module '@xyflow/vue/dist/style.css'
