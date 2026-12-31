# Public Repository Hygiene

`tavernkit` is a public, domain-neutral engineering repository. Every tracked file follows three strict rules:

1. **Zero personal paths or credentials**: Use generic placeholders such as `<workspace-root>` and `<derived-root>`. Keep tokens and private keys out of source, fixtures, docs, and logs.
2. **Zero private project or restricted content identifiers**: Use neutral sample names such as `sample`, `SampleWork`, `hero`, and `@shared_actor:base` across tests and documentation.
3. **Automated CI leak gate**: `.github/workflows/ci.yaml` scans all tracked files on every push and pull request for personal filesystem prefixes, cloud remote prefixes, secret patterns, and SHA-256 digests of blocked private identifiers (avoiding plaintext private words in CI itself).

Built documentation sites and compiled UI bundles remain excluded from `main` and publish solely via automated GitHub Actions artifacts.
