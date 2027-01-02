# `tavernkit` 双向查重与创作留痕自证模块（草案）

- **Status**: `Deferred (Phase 4)`
- **Scope**: 为 `tavernkit` 规划离线文本查重、公开哈希时间轴与局部纠纷核验包导出能力，全程零泄露私有正文。

## 1. `tavernkit audit-similarity`（本地离线查重与自查）

- 基于 n-gram / SimHash / MinHash 在本地计算待发作品与参考样本库的文本重合度。
- 输出高相似句段定位报告：发卡前用于自查防撞车，纠纷时用于导出比对证据。

## 2. `tavernkit provenance record / export`（人类创作留痕与局部举证）

1. **公开哈希时间轴（`PROVENANCE_LOG.jsonl`）**：每次在私有仓提交重要节点时，追加「提交时间戳 + 提交摘要 + 各条目文件 `SHA-256` + 人类增量行数」至公开仓日志；支持配合 GitHub 签名提交或 OpenTimestamps 锚定。
2. **按需局部核验包**：遇到抄袭争议时，仅对涉事 1–3 个文件导出脱敏 `git log -p -- <涉事文件>` 证据包与哈希核验报告，供社区管理员现场与 `PROVENANCE_LOG.jsonl` 比对，免交私有仓权限。

## 3. 作者正版签名配合

- 打包流水线使用长期固定私钥对 `{ project_id, version, canonical_payload_sha256, released_at }` 执行 Ed25519 签名，写入 PNG 块 `aUth`（或 `data.extensions.author_sig`），公钥发布于 `AUTHOR_PUBLIC_KEY.pub`。
