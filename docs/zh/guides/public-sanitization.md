# 公开仓脱敏规范

`tavernkit` 为公开且领域无关的工程仓库，全部受控文件遵循三条硬规则：

1. **零个人路径与凭据**：统一使用 `<workspace-root>`、`<derived-root>` 等通用占位符；源码、夹具、文档与日志严禁出现真实令牌与私钥。
2. **零私有项目与受限题材标识**：测试与文档统一使用 `sample`、`SampleWork`、`hero`、`@shared_actor:base` 等中性示例名。
3. **自动化 CI 防泄露门禁**：`.github/workflows/ci.yaml` 在每次推送与 PR 时扫描全部受控文件，拦截个人路径前缀、云远端前缀、密钥正则与受阻私有标识的 SHA-256 摘要（CI 配置文件自身亦不存储私有词明文）。

文档站构建产物与前端编译包不进入 `main` 分支，仅经 GitHub Actions 产物自动化发布。
