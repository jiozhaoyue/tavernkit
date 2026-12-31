<script setup lang="ts">
import { DialogContent, DialogOverlay, DialogPortal, DialogRoot, DialogTitle } from 'reka-ui'
import { ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { useWorkbenchStore } from '../stores/workbench'

const store = useWorkbenchStore()
const { t } = useI18n()

const baseDraft = ref(store.apiBaseUrl)
const tokenDraft = ref(store.apiToken)

watch(
  () => store.settingsOpen,
  (open) => {
    if (open) {
      baseDraft.value = store.apiBaseUrl
      tokenDraft.value = store.apiToken
    }
  },
)

async function apply() {
  store.apiBaseUrl = baseDraft.value.trim()
  store.apiToken = tokenDraft.value.trim()
  store.settingsOpen = false
  await store.bootstrap()
}
</script>

<template>
  <DialogRoot v-model:open="store.settingsOpen">
    <DialogPortal>
      <DialogOverlay class="fixed inset-0 z-50 bg-black/60" />
      <DialogContent
        class="fixed left-1/2 top-1/2 z-50 w-[92vw] max-w-md -translate-x-1/2 -translate-y-1/2 rounded border border-line bg-surface-panel p-4 text-ink shadow-xl focus:outline-none"
      >
        <DialogTitle class="mb-4 text-sm font-medium">{{ t('settings.title') }}</DialogTitle>
        <form class="space-y-3" @submit.prevent="apply">
          <div>
            <label class="mb-1 block text-xs text-ink-muted" for="api-base-input">
              {{ t('settings.baseUrl') }}
            </label>
            <input
              id="api-base-input"
              v-model="baseDraft"
              type="text"
              placeholder="http://127.0.0.1:7788"
              class="h-9 w-full rounded border border-line bg-surface px-2.5 font-mono text-xs text-ink focus:border-accent focus:outline-none"
            />
          </div>
          <div>
            <label class="mb-1 block text-xs text-ink-muted" for="api-token-input">
              {{ t('settings.token') }}
            </label>
            <input
              id="api-token-input"
              v-model="tokenDraft"
              type="password"
              autocomplete="off"
              class="h-9 w-full rounded border border-line bg-surface px-2.5 font-mono text-xs text-ink focus:border-accent focus:outline-none"
            />
          </div>
          <div class="flex items-center justify-between pt-2">
            <button
              type="button"
              class="h-8 rounded border border-line px-2.5 text-xs text-ink-muted hover:bg-surface-hover hover:text-ink"
              @click="baseDraft = ''; tokenDraft = ''"
            >
              {{ t('settings.reset') }}
            </button>
            <div class="flex items-center gap-2">
              <button
                type="button"
                class="h-8 rounded border border-line px-3 text-xs text-ink-muted hover:bg-surface-hover hover:text-ink"
                @click="store.settingsOpen = false"
              >
                {{ t('app.cancel') }}
              </button>
              <button
                type="submit"
                class="h-8 rounded bg-accent px-3 text-xs font-medium text-white hover:bg-accent-hover"
              >
                {{ t('app.apply') }}
              </button>
            </div>
          </div>
        </form>
      </DialogContent>
    </DialogPortal>
  </DialogRoot>
</template>
