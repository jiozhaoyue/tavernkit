<script setup lang="ts">
import { computed, onMounted, ref, shallowRef, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { useWorkbenchStore } from '../stores/workbench'

const store = useWorkbenchStore()
const { t } = useI18n()

const flowReady = ref(false)
const VueFlowComp = shallowRef<unknown>(null)
const layoutNodes = ref<Array<{ id: string; position: { x: number; y: number }; data: { label: string } }>>([])
const layoutEdges = ref<Array<{ id: string; source: string; target: string; label?: string }>>([])

const allNodes = computed(() => (store.graphState.kind === 'populated' ? store.graphState.data.nodes : []))
const allEdges = computed(() =>
  store.graphState.kind === 'populated'
    ? store.graphState.data.edges
        .map((e, i) => ({
          id: `${e.source ?? e.from}-${e.target ?? e.to}-${i}`,
          source: String(e.source ?? e.from ?? ''),
          target: String(e.target ?? e.to ?? ''),
          label: e.label ?? e.kind,
        }))
        .filter((e) => e.source && e.target)
    : [],
)

async function computeLocalNeighborhood() {
  if (!allNodes.value.length) {
    layoutNodes.value = []
    layoutEdges.value = []
    return
  }
  const center = store.topologyCenter || allNodes.value[0].id
  const keep = new Set<string>([center])
  let frontier = [center]
  for (let h = 0; h < store.topologyHops; h++) {
    const next: string[] = []
    for (const e of allEdges.value) {
      if (frontier.includes(e.source) && !keep.has(e.target)) {
        keep.add(e.target)
        next.push(e.target)
      }
      if (frontier.includes(e.target) && !keep.has(e.source)) {
        keep.add(e.source)
        next.push(e.source)
      }
    }
    frontier = next
  }

  const subNodes = allNodes.value.filter((n) => keep.has(n.id)).slice(0, 32)
  const keepIds = new Set(subNodes.map((n) => n.id))
  const subEdges = allEdges.value.filter((e) => keepIds.has(e.source) && keepIds.has(e.target))

  const ELKMod = await import('elkjs/lib/elk.bundled.js')
  const ELK = ELKMod.default
  const elk = new ELK()
  const graph = await elk.layout({
    id: 'root',
    layoutOptions: {
      'elk.algorithm': 'layered',
      'elk.direction': 'RIGHT',
      'elk.spacing.nodeNode': '28',
      'elk.layered.spacing.nodeNodeBetweenLayers': '56',
    },
    children: subNodes.map((n) => ({ id: n.id, width: 168, height: 38 })),
    edges: subEdges.map((e) => ({ id: e.id, sources: [e.source], targets: [e.target] })),
  })

  layoutNodes.value = (graph.children ?? []).map((c) => {
    const meta = subNodes.find((n) => n.id === c.id)
    return {
      id: c.id,
      position: { x: c.x ?? 0, y: c.y ?? 0 },
      data: { label: meta?.label ?? c.id },
    }
  })
  layoutEdges.value = subEdges
}

onMounted(async () => {
  await import('@xyflow/vue/dist/style.css')
  const mod = await import('@xyflow/vue')
  VueFlowComp.value = mod.VueFlow
  flowReady.value = true
  await computeLocalNeighborhood()
})

watch(
  () => [store.graphState, store.topologyCenter, store.topologyHops],
  () => {
    if (flowReady.value) {
      void computeLocalNeighborhood()
    }
  },
)
</script>

<template>
  <section class="flex h-full min-w-0 flex-1 flex-col bg-surface">
    <div class="flex h-11 shrink-0 items-center gap-3 border-b border-line-subtle px-3 text-xs">
      <label class="flex items-center gap-1.5 text-ink-muted">
        {{ t('topology.center') }}
        <select
          v-model="store.topologyCenter"
          class="h-7 max-w-[200px] rounded border border-line bg-surface-panel px-2 font-mono text-[11px] text-ink focus:border-accent focus:outline-none"
        >
          <option v-for="n in allNodes" :key="n.id" :value="n.id">{{ n.label ?? n.id }}</option>
        </select>
      </label>
      <label class="flex items-center gap-1.5 text-ink-muted">
        {{ t('topology.hops') }}
        <select
          v-model.number="store.topologyHops"
          class="h-7 rounded border border-line bg-surface-panel px-2 text-[11px] tabular-nums text-ink focus:border-accent focus:outline-none"
        >
          <option :value="1">1</option>
          <option :value="2">2</option>
          <option :value="3">3</option>
        </select>
      </label>
    </div>

    <div v-if="!flowReady || store.graphState.kind === 'loading'" class="flex flex-1 items-center justify-center text-xs text-ink-muted">
      {{ t('topology.loading') }}
    </div>
    <div v-else-if="store.graphState.kind === 'error'" class="flex flex-1 items-center justify-center text-xs text-danger">
      {{ store.graphState.message }}
    </div>
    <div v-else-if="!layoutNodes.length" class="flex flex-1 items-center justify-center text-xs text-ink-muted">
      {{ t('topology.empty') }}
    </div>
    <div v-else class="relative flex-1 bg-surface">
      <component
        :is="VueFlowComp"
        :nodes="layoutNodes"
        :edges="layoutEdges"
        :fit-view-on-init="true"
        class="h-full w-full"
      />
    </div>
  </section>
</template>
