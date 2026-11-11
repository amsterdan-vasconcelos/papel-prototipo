# Project conventions

- Keep every maintained source or configuration file at 100 lines or fewer.
- When a file approaches the limit, extract a cohesive module, component, or stylesheet by responsibility.
- Do not split files at arbitrary line boundaries; keep names and module paths descriptive.
- Generated artifacts and dependency lockfiles are exempt because their contents are tool-managed.
- After structural changes, run `cargo fmt --all` and compile the affected workspace packages.
