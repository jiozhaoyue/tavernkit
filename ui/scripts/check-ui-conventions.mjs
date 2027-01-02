#!/usr/bin/env node
import fs from 'node:fs'
import path from 'node:path'

const srcDir = path.resolve(import.meta.dirname, '..', 'src')

const MONO_ALLOW_TARGETS = [
  'src/routes/_app/',
  'src/components/layout/',
  'src/features/errors/',
]

const MONO_ALLOW_PATTERNS = [
  /sha256/i,
  /\.head\.slice\(/,
  /<kbd\b/i,
  /ui-mono-ok:/,
  /monaco/i,
  /command-menu/i,
]

function walk(dir) {
  const out = []
  for (const ent of fs.readdirSync(dir, { withFileTypes: true })) {
    const full = path.join(dir, ent.name)
    if (ent.isDirectory()) out.push(...walk(full))
    else if (/\.(ts|tsx|js|jsx)$/.test(ent.name)) out.push(full)
  }
  return out
}

const files = walk(srcDir)
const errors = []

// Gate 1: font-mono strict allowlist (SHA/hash, <kbd>, code editor only)
for (const file of files) {
  const rel = path.relative(path.resolve(srcDir, '..'), file).replace(/\\/g, '/')
  if (!MONO_ALLOW_TARGETS.some((prefix) => rel.startsWith(prefix))) continue
  const lines = fs.readFileSync(file, 'utf8').split(/\r?\n/)
  lines.forEach((line, idx) => {
    if (!/\bfont-mono\b/.test(line)) return
    const windowText = [lines[idx - 1] ?? '', line, lines[idx + 1] ?? ''].join(' ')
    if (MONO_ALLOW_PATTERNS.some((re) => re.test(windowText))) return
    errors.push(`[font-mono] ${rel}:${idx + 1}: ${line.trim()}`)
  })
}

// Gate 2: forbid raw JSON.stringify dumps inside JSX <pre> blocks in src/routes & src/components
for (const file of files) {
  const rel = path.relative(path.resolve(srcDir, '..'), file).replace(/\\/g, '/')
  if (!rel.startsWith('src/routes/') && !rel.startsWith('src/components/')) continue
  const content = fs.readFileSync(file, 'utf8')
  if (/<pre\b[\s\S]{0,240}JSON\.stringify\s*\(/.test(content)) {
    errors.push(`[raw-pre-json] ${rel}: raw JSON.stringify inside <pre> is forbidden`)
  }
}

// Gate 3: forbid sub-13px arbitrary text and exposed " / " separators in creator routes/layout (WEB-UI-05)
for (const file of files) {
  const rel = path.relative(path.resolve(srcDir, '..'), file).replace(/\\/g, '/')
  if (!rel.startsWith('src/routes/_app/') && !rel.startsWith('src/components/layout/')) continue
  const lines = fs.readFileSync(file, 'utf8').split(/\r?\n/)
  lines.forEach((line, idx) => {
    if (/\btext-\[(?:[0-9]|1[0-2])px\]/.test(line)) {
      errors.push(`[sub-13px] ${rel}:${idx + 1}: ${line.trim()}`)
    }
    const stripped = line.replace(/^\s*\/\/.*$/, '').replace(/\/\*.*?\*\//g, '')
    if (/\}\s+\/\s+\{/.test(stripped) || /`[^`]*\s\/\s[^`]*`/.test(stripped)) {
      errors.push(`[slash-separator] ${rel}:${idx + 1}: ${line.trim()}`)
    }
  })
}

// Gate 4: verify built-in CSS theme packs follow the safe theme-pack contract
for (const name of ['default-dark.css', 'default-light.css']) {
  const themeFile = path.join(srcDir, 'styles', 'themes', name)
  if (!fs.existsSync(themeFile)) {
    errors.push(`[theme-pack] missing built-in theme file: src/styles/themes/${name}`)
    continue
  }
  const raw = fs.readFileSync(themeFile, 'utf8')
  if (/@import\b|url\s*\(|expression\s*\(|<\s*\/?\s*style/i.test(raw)) {
    errors.push(`[theme-pack] forbidden construct inside src/styles/themes/${name}`)
  }
  for (const required of ['--background:', '--foreground:', '--tk-bg:', '--tk-accent:']) {
    if (!raw.includes(required)) {
      errors.push(`[theme-pack] missing token ${required} in src/styles/themes/${name}`)
    }
  }
}

// Gate 5: Zod backend contract checks (prevent guessed fields like dirty?: boolean)
const typesPath = path.join(srcDir, 'lib', 'types.ts')
const typesText = fs.readFileSync(typesPath, 'utf8')
if (/dirty\s*:\s*z\.boolean/.test(typesText)) {
  errors.push('[zod-contract] src/lib/types.ts: GitStatus must use dirty_count (backend truth), not dirty boolean')
}
if (!/dirty_count\s*:\s*z\.number/.test(typesText)) {
  errors.push('[zod-contract] src/lib/types.ts: missing dirty_count in GitRepoStatusSchema')
}
if (!/SkillSourceReportSchema/.test(typesText) || !/SkillTargetReportSchema/.test(typesText)) {
  errors.push('[zod-contract] src/lib/types.ts: SkillsReportSchema must use strict SkillSourceReportSchema/SkillTargetReportSchema')
}
if (/rec\.score\s*\?\?\s*rec\.count/.test(typesText)) {
  errors.push('[zod-contract] src/lib/types.ts: mixing metric units via rec.score ?? rec.count is forbidden')
}

if (errors.length > 0) {
  console.error('UI convention gates failed:')
  for (const err of errors) console.error('  -', err)
  process.exit(1)
}
console.log(`UI convention gates passed (${files.length} source files checked).`)
