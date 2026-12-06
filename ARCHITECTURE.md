# Architecture

## Overview

Lamsid is a Progressive Web App backed by a JSON API, a PostgreSQL database and S3-compatible
object storage. The browser loads the static web app from nginx, which also forwards `/api/` to
the API; the API is the only component that talks to the database. The whole stack runs from
[docker-compose.yaml](docker-compose.yaml); commands to build and run it are in the
[README](README.md#getting-started).

```mermaid
flowchart LR
    browser["Browser<br/>(phone)"]
    subgraph web["lamsid-web image"]
        nginx["nginx<br/>static files + reverse proxy"]
    end
    subgraph api["lamsid-api image"]
        server["lamsid-api<br/>axum"]
    end
    postgres[("PostgreSQL")]
    seaweedfs[("SeaweedFS<br/>S3")]

    browser -->|"HTTP: /, /assets/, service worker"| nginx
    browser -->|"HTTP: /api/…"| nginx
    nginx -->|"HTTP: /… (prefix stripped)"| server
    server -->|"sqlx"| postgres
```

## Components

### `lamsid-api`

The Rust HTTP server in [lamsid-api/](lamsid-api/), built on `axum`, with `aide` generating the
OpenAPI document from the router. It owns the database schema and applies its migrations
([lamsid-api/migrations/](lamsid-api/migrations/)), embedded in the binary, on start-up, before it
listens. It serves:

- `/openapi.json`, the generated OpenAPI document;
- `/docs`, the Scalar reference rendering it;
- `/healthz`, which answers `200` while the database answers a query and `503` otherwise.

The last two stay out of the OpenAPI document: they are pages and probes, not operations. The
configuration ([lamsid-api/src/config.rs](lamsid-api/src/config.rs)) is read once at start-up, from
flags or environment variables. On `SIGTERM` or `SIGINT` the server stops accepting connections,
lets in-flight requests finish, closes the database pool and exits.

### `lamsid-web`

The React and TypeScript client in [lamsid-web/](lamsid-web/), served as static files by nginx
([lamsid-web/nginx/](lamsid-web/nginx/)). Every string it shows comes from the French catalog,
[lamsid-web/src/i18n/fr.ts](lamsid-web/src/i18n/fr.ts), through `i18next`, and the web app
manifest takes its name and description from the same catalog. It is an installable Progressive
Web App: the manifest and a Workbox service worker are generated at build time
([lamsid-web/pwa.config.ts](lamsid-web/pwa.config.ts)), and the favicon and PNG icons are rendered
from [lamsid-web/public/logo.svg](lamsid-web/public/logo.svg) during the same build.

### PostgreSQL

The store of the API's data, owned by `lamsid-api` through its migrations.

### SeaweedFS

The S3-compatible object store of the stack, where audio files belong: they are large, immutable
once recorded, and served as they are, which an object store does better than a database. No
component reads or writes it: the API holds no S3 client.

## Data flow

A page load: nginx serves `index.html` and the content-hashed assets; the service worker then
precaches the app shell, so a later visit opens with no network. Every navigation the app handles
is answered with the cached `index.html`, except `/api/…` and `/healthz`, which always go to the
network, and the service worker caches no runtime request.

An API call from the browser goes to `/api/…` on the page's own origin; nginx strips the prefix and
forwards it to `lamsid-api`.

## Design decisions

- **One origin for the web app and the API.** nginx serves both, so the browser makes no
  cross-origin request and the API needs no CORS policy. The `/api` prefix is what the service
  worker and nginx route on; the API itself serves its routes without it. The Vite dev server
  reproduces the same proxy.
- **Migrations run inside the API, at start-up.** The schema and the code that reads it ship in
  one binary, so they cannot drift apart; the cost is that every start checks the migration table.
- **The health check goes through the binary.** The API image is distroless, with no shell and no
  HTTP client: `lamsid-api healthcheck` probes `/healthz` on the local port, and the image's
  `HEALTHCHECK` runs it.
- **A statically linked API.** The binary is built against musl, so the runtime image is
  `distroless/static`: no libc and no package to patch.
- **French only, through i18n.** The interface has one language, yet no string is written in a
  component: the catalog's shape types every key (`i18next.d.ts`), so a second language is a second
  catalog of the same shape.
- **The logo is the source of every icon.** The SVG is the logo's only file; the favicon and the
  PNG icons, maskable and Apple touch icons included, are rendered from it at build time, so no
  raster is committed and none can drift from it.

## Invariants and constraints

- Only `lamsid-api` connects to PostgreSQL, and only its migrations change the schema.
- No string shown to a user is written outside [lamsid-web/src/i18n/](lamsid-web/src/i18n/).
- The service worker never answers `/api/…` or `/healthz`.
- Both images run as the non-root user 65532.

## Limitations

- The interface exists in French only.
- The stack runs from Docker Compose only: there is no other deployment target.
