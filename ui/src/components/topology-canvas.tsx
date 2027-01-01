import { useEffect, useMemo, useRef } from 'react'
import {
  Background,
  BackgroundVariant,
  Controls,
  MiniMap,
  Position,
  ReactFlow,
  type Edge,
  type Node,
  type ReactFlowInstance,
} from '@xyflow/react'
import '@xyflow/react/dist/style.css'

export interface FlowNodeData extends Record<string, unknown> {
  label: string
  kind?: string
  domain?: string
  stage?: number
}

export type FlowNode = Node<FlowNodeData>
export type FlowEdge = Edge

interface TopologyCanvasProps {
  nodes: FlowNode[]
  edges: FlowEdge[]
  direction: 'LR' | 'TB'
  fitSignal: string
  onNodeSelect: (node: FlowNode) => void
}

export default function TopologyCanvas({
  nodes,
  edges,
  direction,
  fitSignal,
  onNodeSelect,
}: TopologyCanvasProps) {
  const rfRef = useRef<ReactFlowInstance<FlowNode, FlowEdge> | null>(null)

  const orientedNodes = useMemo(() => {
    const srcPos = direction === 'LR' ? Position.Right : Position.Bottom
    const tgtPos = direction === 'LR' ? Position.Left : Position.Top
    return nodes.map((n) => ({ ...n, sourcePosition: srcPos, targetPosition: tgtPos }))
  }, [nodes, direction])

  useEffect(() => {
    const inst = rfRef.current
    if (!inst || orientedNodes.length === 0) return
    const timer = window.setTimeout(() => {
      void inst.fitView({ padding: '10%', duration: 180 })
    }, 80)
    return () => window.clearTimeout(timer)
  }, [fitSignal, orientedNodes.length])

  return (
    <ReactFlow<FlowNode, FlowEdge>
      nodes={orientedNodes}
      edges={edges}
      fitView
      fitViewOptions={{ padding: '10%' }}
      minZoom={0.25}
      maxZoom={2}
      onInit={(inst) => {
        rfRef.current = inst
      }}
      onNodeClick={(_ev, node) => onNodeSelect(node)}
      proOptions={{ hideAttribution: true }}
      className='h-full w-full'
    >
      <Background variant={BackgroundVariant.Dots} gap={20} size={1} color='var(--border)' />
      <Controls showInteractive={false} className='!border-border !bg-card !text-foreground' />
      <MiniMap
        pannable
        zoomable
        nodeColor='var(--muted-foreground)'
        maskColor='color-mix(in oklab, var(--background) 78%, transparent)'
        className='hidden !border !border-border !bg-card sm:block'
      />
    </ReactFlow>
  )
}
