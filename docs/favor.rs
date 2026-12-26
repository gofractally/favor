/// @action set_line
/// Set the sender's side of a tie. This creates the tie if needed. The other
/// account starts with a zero limit, zero fee and forwarding off. A change
/// preserves the recorded balance and invalidates quotes using this tie.
/// @auth The account extending good will signs for its own side.
/// @param peer Existing account distinct from the sender.
/// @param unit Built-in unit code. Use the public units query to discover codes and decimal places.
/// @param limit Good will in whole steps, from zero to 9,000,000,000,000,000. Zero ends the extension.
/// @param fee_ppm Part kept for passing a favor toward this peer, in millionths. The range is 0 through 1,000,000.
/// @param forwarding Allow the sender to pass other people's favors toward this peer. Direct favors remain possible when disabled.
/// @return No value. Read tie as either participant to see the updated settings.
/// @example {"peer":"bob","unit":1003,"limit":150,"fee_ppm":0,"forwarding":false}
fn set_line() {}

/// @action set_receiving
/// Choose whether other people need one of your requests to record a favor you showed them. The service checks the current preference when quoting and when recording.
/// @auth The sender changes its own preference.
/// @param request_only True requires a matching request. False allows a quote without a request. The default is false.
/// @return No value. The settings query exposes requestOnly.
/// @example {"request_only":true}
fn set_receiving() {}

/// @action create_request
/// Register a single-use request under the sender's account. The same hash may exist under a different owner. A used or revoked request is removed. An expired row stays until its owner revokes it.
/// @auth The sender owns the request and will be the payee.
/// @param hash SHA-256 digest of the request's random 32-byte secret. Submit the 32 digest bytes and keep the original secret on the requesting device.
/// @param unit Built-in code for the requested unit.
/// @param amount Exact amount in whole steps, up to 9,000,000,000,000,000. Zero accepts any positive amount within the limit.
/// @param expires_at Absolute chain time in seconds. It must be in the future and at most 30 days from the current block.
/// @param payer Optional existing account distinct from the sender. If absent, anyone who holds the secret may use the request subject to the normal quote rules.
/// @return No value. The client plugin returns its own locally generated secret to the creating view.
fn create_request() {}

/// @action revoke_request
/// Withdraw an open or expired request. A missing row is an error, including when a request was already used or withdrawn.
/// @auth Only the request owner can remove its row.
/// @param hash The 32-byte digest registered by create_request for this sender.
/// @return No value. Quotes bound to the request can no longer be recorded.
fn revoke_request() {}

/// @action pay
/// Record a favor shown to the sender along a quoted path. The service rechecks the current key epoch, quote boundaries, request, tie revisions, fees and capacity before updating balances. Each participant gets a receipt. A matching request is consumed once.
/// @auth The sender must be the payer bound into the quote.
/// @param payee Account that showed the favor, matching the quoted payee.
/// @param unit Built-in code matching the quote.
/// @param amount Positive amount shown by the payee, in whole steps before forwarding fees.
/// @param max_total Maximum amount the sender agrees to record including fees. The quoted total must fit this bound.
/// @param encoded_route The exact 491 bytes returned by quote. A quote lasts up to 60 seconds and never outlives its request.
/// @param reference The same 16 bytes used to obtain the quote. Each sender can use a reference only once across pay and settle.
/// @param memo UTF-8 note up to 256 bytes. Only the two endpoints receive it in their receipts.
/// @return The sender's new receipt number. Each other participant has its own numbering.
fn pay() {}

/// @action settle
/// Acknowledge that a peer returned part or all of a favor previously shown by the sender. This reduces the balance directly between the two accounts and writes a receipt for each.
/// @auth The account with the balance in its favor records the return.
/// @param peer Other existing account on the tie, distinct from the sender.
/// @param unit Code of the unit on that tie.
/// @param amount Positive number of steps up to both the outstanding balance in the sender's favor and the per-amount maximum.
/// @param nonce Fresh 16-byte reference. Reusing a reference previously accepted for pay or settle by this sender fails.
/// @return The sender's own new receipt number.
fn settle() {}

/// @action invite_favor
/// Record the original favor of an invitation in PSI units. The inviter extends the same amount with forwarding enabled and no fee. The newcomer starts with no extension and forwarding disabled. Both receive invitation receipts.
/// @auth Only the invite service can call this action.
/// @param newcomer Newly created account. An existing tie with anyone in any unit prevents this operation.
/// @param inviter Existing account that provided the invitation. It must differ from the newcomer.
/// @param amount Positive count of the smallest PSI steps, at most 9,000,000,000,000,000. One PSI is 10,000 steps.
/// @return No value. The action records the relationship without moving tokens.
fn invite_favor() {}

/// @action rotate_key
/// Provision the routing key or replace it and advance the epoch. Existing unrecorded quotes become unusable. Use the authenticated settings query to check routingReady.
/// @auth Only the favor service account can provision or rotate the key.
/// @param secret Exactly 32 random bytes supplied by the operator. The provisioned value is part of the service state and its provisioning transaction.
/// @return No value. The first epoch is one.
fn rotate_key() {}

/// @type AccountNumber
/// A Psibase account identifier. Clients display the canonical account name and use the platform codec when encoding it.
struct AccountNumber;

/// @type Unit
/// A 16-bit code for a built-in unit. Read units for the number of decimal places. For example, code 1003 is HOUR and 150 steps mean 1.50 hours.
struct Unit;

/// @type Line
/// A pair of accounts in a single unit. Its secondary key orders the two account numbers so that both people address one balance.
/// @field id Stable identifier referenced by route hops.
/// @field unit Built-in unit shared by every amount on this tie.
/// @field low Account with the smaller numeric identifier.
/// @field high Account with the larger numeric identifier.
/// @field low_limit Good will low extends to high in whole steps.
/// @field high_limit Good will high extends to low in whole steps.
/// @field balance Signed balance. Positive favors low, negative favors high and zero means the favors balance.
/// @field low_fee Millionths kept by low when forwarding toward high.
/// @field high_fee Millionths kept by high when forwarding toward low.
/// @field low_forward Whether low passes other people's favors toward high.
/// @field high_forward Whether high passes other people's favors toward low.
/// @field revision Increases on each set_line and allows the service to reject stale routes.
struct Line;

/// @type Receipt
/// A history row for one participant. A single favor can create receipts with different numbers and views for different participants.
/// @field owner Account whose history contains this row.
/// @field id Per-owner sequence number starting at one.
/// @field kind Meaning of this entry from the owner's point of view.
/// @label kind ReceiptKind
/// @value kind 1 ShownToYou You recorded a favor shown to you.
/// @value kind 2 ShownByYou Somebody recorded a favor you showed them.
/// @value kind 3 PassedOn A favor passed between two other people through you.
/// @value kind 4 ReturnRecorded You recorded that your peer returned a favor.
/// @value kind 5 Returned Your peer recorded that you returned a favor.
/// @value kind 6 InviteShownToYou You received your inviter's original favor.
/// @value kind 7 InviteShownByYou You provided a new account's invitation.
/// @field unit Built-in unit for both amounts.
/// @field incoming Optional adjacent account on the incoming side of the route, or the peer on a return.
/// @field outgoing Optional adjacent account toward which the favor was passed.
/// @field received Whole steps received on the incoming side. For the recorder this is the size of the favor before fees.
/// @field sent Whole steps placed on the outgoing tie, including applicable forwarding fees.
/// @field memo Note visible on the endpoints' receipts. Empty for intermediaries, invitations and returns.
/// @field time Block time of the record in seconds.
struct Receipt;

/// @type Counter
/// Shared identifier allocation for service rows.
/// @field key Counter selector. The service uses one for tie identifiers.
/// @field next Identifier to allocate next.
struct Counter;

/// @type Payment
/// Persistent record that a sender used a reference. The service checks it before accepting either pay or settle.
/// @field payer Sender that recorded the favor or return.
/// @field nonce The 16-byte reference that sender has consumed.
struct Payment;

/// @type RouteKey
/// Singleton used to seal and verify route quotes. The public settings response reports readiness without including this row.
/// @field key Singleton primary key, always zero.
/// @field epoch Increasing generation number for rejecting quotes sealed before rotation.
/// @field secret Current 32-byte routing key in service state.
struct RouteKey;

/// @type Preference
/// One account's choice about recording favors shown by that account.
/// @field user Account that controls this preference.
/// @field request_only Whether a matching request is required. An absent preference defaults to false.
struct Preference;

/// @type Request
/// A request identified by its owner and digest. Successful recording or revocation removes it.
/// @field owner Payee that made the request.
/// @field hash SHA-256 digest of the 32-byte request secret.
/// @field unit Unit required by the request.
/// @field amount Required number of steps. Zero allows any valid positive amount.
/// @field expires_at Last chain second in which the request can be used.
/// @field payer Optional account allowed to use this request.
struct Request;

/// @type Sequence
/// Per-account allocator for history entries. A receipt can be written without scanning history.
/// @field owner Account whose receipts are being numbered.
/// @field next Next unused entry number for this owner.
struct Sequence;
