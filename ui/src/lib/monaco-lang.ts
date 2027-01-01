export function detectMonacoLang(path: string): string {
  const low = path.toLowerCase()
  if (low.endsWith('.yaml') || low.endsWith('.yml')) return 'yaml'
  if (low.endsWith('.md') || low.endsWith('.markdown')) return 'markdown'
  if (low.endsWith('.json')) return 'json'
  if (low.endsWith('.ts') || low.endsWith('.tsx')) return 'typescript'
  if (low.endsWith('.js') || low.endsWith('.mjs')) return 'javascript'
  if (low.endsWith('.rs')) return 'rust'
  return 'plaintext'
}
