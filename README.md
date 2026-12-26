# Favor

Favor lets two people keep a nonbinding record of favors given and returned. Both people choose how much good will to extend and whether a favor can pass through them. The units describe amounts. Recording a favor moves no tokens.

## Build, test and run

1. In PsiDE open this folder or clone **gofractally/favor**. Use a kit with the system SDK pinned in [pside.lock](pside.lock).
2. Open **Tests → Discover** to list the tests in the working files. Select one case, a suite or **Run all**. The first run compiles the Rust ledger, routing and envelope tests from this checkout. Repeat runs reuse that compilation until the inputs change.
3. Choose **Build**. PsiDE verifies the five service interfaces before compiling the service, query service, client plugin, CLI and both web pages. The local SDK and the files in this repository suffice for building and browser testing offline.
4. To exercise a live service, use **Run in Home** on your private development chain. Review the network package replacement and choose **Build & upgrade in Home**. Open Favor as a test user. In **People**, extend 1.50 HOUR to a second test user. Sign in as that user and check the same amount on the other side of the tie.

A new network needs a routing key provisioned once by the operator of **@favor** before it can issue quotes. Check `settings { routingReady }` through the authenticated query service. The app can manage good will while routing is unavailable. Upgrades should preserve the existing key. Keep operator credentials and key material outside the project.

## Where to work

| Path | Responsibility |
| --- | --- |
| [pside.json](pside.json), [network.json](network.json) | Compiler inputs and package identity for **@favor** and **@favor+1** |
| [rust/favor-core](rust/favor-core/src) | Unit table, receipts, routing, quote envelopes and pure Rust tests |
| [rust/favor](rust/favor/src), [rust/favor-service](rust/favor-service/src) | Contract, tables and service entry |
| [rust/r-favor](rust/r-favor/src) | Private queries and [schema](rust/r-favor/query.graphql) |
| [rust/favor-client-plugin](rust/favor-client-plugin/src), [rust/favor-client-api](rust/favor-client-api/src) | Client calls, events and per-device request state |
| [rust/favor-cli-view](rust/favor-cli-view/src) | Terminal interface |
| [ui](ui/src), [site](site) | Home app, welcome page, content policy and assets |
| [tests](tests), [native](native) | PsiDE test runner and additional native suites |

## Dependencies

The [interface lock](dependencies.lock) pins the reviewed subsets of Accounts, HTTP, Invite, Profiles and Transact in [deps](deps). **Dependencies** in PsiDE checks the selected methods against the source snapshots. Existing Rust calls use the SDK service wrappers and checked-in client APIs. The [app manifest](psibase.json) explains why the client asks Profiles for names and pictures and why the welcome page consults Invite. [network.json](network.json) preserves the installed network package requirements.

The SDK provides React, the common library and Rust build inputs. The [QR encoder](ui/vendor/versions.json) runs locally so the request link stays on the device. The test renderer uses React DOM 19.2.7 and is absent from the deployed site. The [native test guide](native/README.md) describes the pinned platform sources, vendor verification and chain tests.

## Test coverage

**114 tests** run in the browser. The 77 original UI cases cover rendering, forms, units, requests, the model, privacy and invitations. Two additional tests check actual QR image generation and visibility-aware debouncing. The 35 Rust cases exercise 12 unit and entry rules, 13 routing rules and 10 envelope checks, including byte compatibility with the Cargo build. PsiDE instantiates the Rust module afresh for each test. The browser suite uses a test plugin and never needs a login.

The test-only [clock](tests/clock.ts) advances the model's timer while preserving the ordering of callbacks and pending promises. It lets the tests verify the 50 ms refresh threshold without sleeping between events. Production browser timers are unchanged.

Use the [native suites](native/README.md) for the real contract, query, plugin and terminal host. The service tests install the two Wasm files produced by PsiDE on disposable chains.

## TypeScript and API documentation

The [API guide](docs/API.md) gives the query endpoints, client methods, authorization rules and request lifecycle. Use Node 22 or later with the PsiDE kit directory containing `typecheck.mjs`. On macOS that directory is `PsiDE.app/Contents/Resources/lib/PsiDE` inside the app bundle. No npm installation is needed.

```sh
node scripts/typecheck.mjs /path/to/PsiDE-kit
node scripts/typecheck.mjs /path/to/PsiDE-kit ../favor-release/schema
```

The first command runs the SDK's strict checker over both web entries, their TypeScript modules and the browser tests. The SDK checks calls into JavaScript using local declarations. The second command also validates the [contract](docs/favor.rs) and [query service](docs/favor-rpc.rs) annotations against the built schema files. Supply the schema directory from your own clean build.

## Psibase workspace

This repository owns the app sources and tests. Psibase pins a checkout at
`packages/user/Favor/app`. Edit shared files here and update the pin
after testing. The `platform/` directory holds workspace-specific entry points,
tests and implementation files that depend on the host version or layout.
Paths in those files are relative to their locations in `packages/user/Favor`.

The platform tests exercise the active claim and stored-code interfaces. The Node runner applies the host and timer substitutions from `tests/pside.json` to the shared browser cases.

Run `npm ci`, `npm run build` and `npm test` from
`packages/user/Favor/ui` in a configured Psibase checkout to check the
workspace integration. Use PsiDE’s Tests panel for the standalone project.
