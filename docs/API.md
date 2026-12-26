# Favor API

Favor records who showed whom a favor and what came back. It never transfers funds. A tie belongs to two accounts and one built-in unit. Each account controls its own limit, forwarding permission and fee. For a 1.50 hour favor, the unit is `1003` and the integer amount is `150`. Store whole steps. Ask for the unit's decimal places before displaying or parsing an amount.

## Read the service

The query service **@favor+1** handles requests at Favor's own host. Get the binary schema from **GET /pql-schema**, compile the desired fields with the Psibase PQL client and send the compiled request to **POST /pql**. Decode the binary PSSZ response through that client. The [GraphQL schema](../rust/r-favor/query.graphql) describes fields and arguments. This example is query source for the compiler.

```graphql
{
  settings { requestOnly routingReady serverTime }
  people(first: 10) {
    nodes { peer unit youExtend theyExtend shownToYou shownByYou }
    pageInfo { hasNextPage endCursor }
  }
}
```

Only `units` is public. The HTTP service supplies the session. A request forwarded through another app or sent to a different host has no private identity at Favor. The [HTTP dispatcher annotations](favor-rpc.rs) describe the request and response types.

| Field | Result |
| --- | --- |
| `units` | Code, letters, name and decimal places for each supported unit. |
| `people` | The signed-in account's ties, ordered by unit and peer. |
| `tie(peer, unit)` | One tie, or null if the relationship is absent. |
| `settings` | Request policy, routing readiness and current chain time in seconds. |
| `history` | Receipts in increasing account-local order. Select `last` for the latest entries. |
| `requests` | Unused requests by digest, including expired requests until revoked. |
| `quote(payee, unit, amount, reference, requestSecret)` | A sealed route, amount, fee, total and expiry. Supply a fresh 16-byte reference and, if required, a 32-byte request secret. |

Connections take `first` and `after` for forward paging, or `last` and `before` for backward paging. Choose one count. The default is 25 rows and the upper bound is 50. Pass the returned cursor through unchanged.

## Use the client plugin

The Home and terminal views use [the typed interface](../ui/src/plugin.ts). User operations require a signed-in session and calls from Favor's own view. The plugin also exposes its local unit table to that view before sign-in. The TypeScript bridge represents binary fields as hexadecimal and accepts decimal integer strings for large quantities.

```ts
import { clientPlugin } from "@psibase/common-lib";
import type { FavorEvents, FavorMethods } from "../ui/src/plugin";

const favor = clientPlugin<FavorMethods, FavorEvents>();
const page = { first: 10, after: null, last: null, before: null };
const ties = await favor.call("people", { page });
const hours = ties.edges.filter(edge => edge.node.unit === 1003);
```

| Method | Purpose |
| --- | --- |
| `login({user, service, chain})` | Host lifecycle callback. The plugin uses the host's authenticated identity. |
| `made_by_invite({id})` | Ask Invite whether this invitation created the current account. |
| `units({})` | Read the local unit table. |
| `people({page})`, `tie({peer, unit})` | Read ties or one relationship. |
| `profiles({accounts})` | Request names and pictures through Profiles, up to 50 accounts. Keep names visible if permission is declined. |
| `settings({})` | Read `request_only`, `routing_ready` and `server_time`. |
| `history({page})` | Read the newest receipts first. The plugin reverses the service's order. |
| `requests({page})` | Read requests and attach unexpired secrets available on this device. |
| `extend({peer, unit, amount, fee_ppm, forwarding})` | Set your side of a tie. A zero amount ends your extension and preserves the balance. |
| `set_receiving({request_only})` | Require a matching request for favors you show. |
| `create_request({unit, amount, valid_seconds, from})` | Make a request lasting 1 to 2,592,000 seconds. Zero amount allows any valid positive amount. Empty `from` permits any holder of the secret. |
| `revoke_request({hash})` | Remove your unused request using its 32-byte digest. |
| `quote({payee, unit, amount, request_secret})` | Preview a favor someone showed you. The plugin creates the reference. Pass null when no secret is needed. |
| `record_favor({quote, memo})` | Confirm the exact quote, with an optional note up to 256 UTF-8 bytes. |
| `reference({})` | Obtain a fresh 16-byte identifier for a return. |
| `record_return({peer, unit, amount, reference})` | Acknowledge a return against the amount you previously showed this peer. |

Show the quote's total and fee before recording. A quote lasts at most 60 seconds. Request expiry, changed settings or a key rotation may invalidate it sooner. If the result of a submission is uncertain, refresh the history before issuing another. Reuse the same reference when retrying the same return. Successful writes return a `Done` confirmation with the block, transaction and any reference. Creation returns a `Made` record with the confirmation and request secret. Keep that secret out of logs. Favor's share link stores it in the URL fragment.

Subscribe to the plugin's `changed` event to refresh visible data. Dispose of the subscription when the view unmounts. [The model](../ui/src/model.ts) coalesces notifications and postpones reads while hidden.

## Service actions and verification

[Contract annotations](favor.rs) cover each action, parameter and stored type. The plugin maps `extend` to `set_line`, `record_favor` to `pay` and `record_return` to `settle`. Only **@invite** can call `invite_favor`. Only **@favor** can call `rotate_key`. There are no UI commands for those two operations.

The two annotation files live outside the compiled Rust sources. The [verification script](../scripts/typecheck.mjs) checks them against the actual service schema bytes in a PsiDE release, including coverage of all named types, fields, actions and parameters. Each generated document binds to its schema's SHA-256 digest.
