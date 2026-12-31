# tavernkit/ui

High-density three-pane workbench (Vue 3.5, Vite 6, Pinia, Vue Router Hash, Tailwind CSS 3, Reka UI, TanStack Table, Zod, vue-i18n, lazy-loaded Vue Flow + ELK).

## Development

```bash
pnpm install
pnpm run typecheck
pnpm test
pnpm run build
```

Serve the compiled bundle directly from the Rust backend:

```bash
tavernkit serve --workspace <workspace-root> --ui-dist ui/dist --datasets-dir <optional-datasets-dir>
```

Keep API tokens strictly in runtime memory (entered via the Connection Settings dialog); never commit secrets or private endpoints.
