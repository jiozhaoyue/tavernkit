# Phone + Desktop + Git + Cloud Drive: Multi-Device Distributed Workflow

Goal: **whether your desktop is on or off, you can open the same workspace, edit YAML/Markdown safely, catch errors, and sync across phone, desktop, and cloud storage.**

## 1. Three Channels, Clear Roles

| Channel | When to Use | What Flows Here | Key Benefit |
| --- | --- | --- | --- |
| **1. Online parity (desktop on)** | At home or reachable via tunnel/SSH | Full `.code-workspace` + single UI `ui/dist` | 100% desktop parity on phone: multi-root tree, terminal, Git diff, relation graph. |
| **2. Offline distributed Git (desktop off)** | Commuting, traveling, independent edits | Parent repo + submodules (pure YAML / MD / regex / scripts) | True distributed workflow: offline commits, conflict diffs, GitHub Actions `check` on push. |
| **3. Cloud archive & direct drop** | Grabbing builds, reading/editing `LIVE_BOOK.md` or loose drafts | Releases, backups, **non-`.git`** plain-text drop folder | Direct phone cloud-app access while keeping `.git` protected from bidirectional overwrite corruption. |

## 2. Channel 1: Online Parity (Desktop On)

1. Generate focused multi-root workspaces (gitignored under `.runtime/workspaces/`):
   ```bash
   tavernkit workspace emit-editor --workspace <workspace-root> --all
   ```
   Bundles main lorebook + `Characters/Regex/Scripts` drawers + `depends_on` dependencies (with `[Dep:NSFW-Isolated]` labels) and protects `**/originals/**` and `**/.tavernkit/locks.yaml` as read-only.
2. Pick a verified free port and launch VS Code Web (or `code tunnel`):
   ```bash
   code serve-web \
     --host 127.0.0.1 \
     --port <free-port> \
     --default-workspace <workspace-root>/.runtime/workspaces/<unit_id>.code-workspace \
     --connection-token-file <token-file> \
     --accept-server-license-terms
   ```
3. Optionally launch `tavernkit serve` for the single UI (`ui/dist`):
   ```bash
   TAVERNKIT_API_TOKEN="<strong-random-token>" tavernkit serve \
     --workspace <workspace-root> \
     --bind 0.0.0.0:<another-free-port> \
     --ui-dist <tavernkit-root>/ui/dist
   ```
4. Open via authenticated HTTPS reverse proxy / SSH port forward on your phone and install as a PWA.

## 3. Channel 2: Offline Distributed Git (Desktop Off)

### Initial Clone (Include Submodules)

- **Android (Termux)**:
  ```bash
  pkg install git lazygit neovim
  git clone --recurse-submodules <parent-remote-url> my-workspace
  cd my-workspace
  ```
- **iOS (Working Copy) / Mobile Git apps**: enable submodule cloning so every submodule holds live files.

### Editing & Unlocking

- Edit entities under `Lorebooks/<Work>/entities/.../*.yaml` or jot thoughts in `QUICK_NOTES.md`.
- Need to edit a locked field? Check `- [x] unlock: L-work-001 <reason>` inside `UNLOCK_REQUESTS.md`; desktop or CI runs `tavernkit lock-check <project> --consume-requests`.

### Committing & Pushing (Submodules First!)

```bash
# 1. Commit & push inside the edited submodule first
cd Lorebooks/SampleWork
git checkout main
git pull --ff-only
git add -A && git commit -m "edit: update hero profile"
git push

# 2. Return to parent repo and push updated submodule pointer
cd ../..
git pull --ff-only
git add Lorebooks/SampleWork
git commit -m "chore: bump SampleWork submodule"
git push
```

- Regular folders (without their own `.git`) commit directly in the parent repo.
- Back on desktop: `git pull --ff-only --recurse-submodules`.

### Error Checking Without a Desktop

- Configure GitHub Actions on parent/submodules to run `tavernkit check` on every push.
- Optionally place a matching `tavernkit` binary in Termux for offline local `check`, `build`, `triage`, and `live-book`.

## 4. Channel 3: Cloud Archive (`rclone`) & Optional Syncthing

> [!WARNING]
> **Avoid pointing bidirectional cloud sync (`rclone bisync`) or mounted cloud drives at directories containing `.git`**. Duplicate conflict files and partial writes corrupt Git indexes.

1. **One-way backup to cloud** (using alias registered in `workspace.yaml` `archive_remotes`):
   ```bash
   tavernkit archive --src <workspace-root> --remote <remote_key>
   ```
   Uses `rclone copy --backup-dir <remote>_history/<timestamp>` so overwritten versions move to dated history.
2. **Phone downloads**: publish compiled artifacts to `<derived-root>/releases/<tag>/` and mirror into cloud `Releases/` for direct reading or SillyTavern import.
3. **Round-tripping plain drafts from cloud**: keep a dedicated **non-`.git`** plain-text drop folder; pull into `<derived-root>/_workspace/drive_pull_YYYY-MM-DD/`, verify size/hashes, merge into Git, and run `tavernkit check`.
4. **Optional Syncthing**: sync **non-`.git`** drop/release folders only, ignoring `.git`, `.runtime`, `node_modules`, and `dist` in `.stignore`.

## 5. Top 5 Mobile Pitfalls

1. **Detached HEAD in submodules**: switch back to `main` before committing.
2. **Forgetting to bump the parent pointer**: always push inside submodules first, then the parent repo.
3. **Full-width colons or tabs in YAML**: mobile keyboards insert smart punctuation; run `tavernkit check` to catch exact lines.
4. **CRLF line-ending churn**: enforce `* text=auto eol=lf` in `.gitattributes`.
5. **Overwriting concurrent edits**: inspect `git diff` or `tavernkit` side-by-side Diff before committing conflict resolutions.
