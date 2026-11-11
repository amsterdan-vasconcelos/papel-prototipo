# Fluxo

Aplicação de tabelas e documentos organizados em workspaces. O monorepo usa Turborepo para coordenar a API Axum e o cliente SvelteKit; Cargo compila os crates Rust independentes.

## Desenvolvimento

Requisitos: Rust, Node.js e pnpm.

```sh
pnpm install
pnpm dev
```

Isso inicia a API em <http://127.0.0.1:8000/api/v1> e a web em <http://127.0.0.1:3000>. Também é possível iniciar cada app com `pnpm dev:api` ou `pnpm dev:web`.

Use `pnpm build` para compilar e `pnpm check` para verificar os apps. O banco local fica em `data/fluxo.db` por padrão. As configurações ficam no `.env`, a partir do arquivo `.env.example`.

## Configuração

- `FLUXO_API_ADDR`: endereço da API (padrão `127.0.0.1:8000`).
- `FLUXO_API_URL`: URL base da API usada pela web (padrão `http://127.0.0.1:8000`).
- `FLUXO_DB_PATH`: caminho do banco local (padrão `data/fluxo.db`).
- `RESEND_API_KEY` e `RESEND_FROM_EMAIL`: envio de e-mails de autenticação.

## Estrutura

```text
apps/
├── api/                 # Axum, regras de negócio e persistência Turso
└── web/                 # SvelteKit SSR, cliente HTTP da API
packages/
└── api-contract/        # DTOs Rust compartilhados do contrato HTTP
```

Cada app Rust tem seu próprio `Cargo.toml`; não há workspace Cargo na raiz. A API usa `packages/api-contract` como dependência local. A web e a API são pacotes pnpm coordenados pelo Turborepo.
