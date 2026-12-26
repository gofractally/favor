/// @action serveSys
/// Serve Favor's binary query endpoints and the files in its site folder.
/// GET /pql-schema provides the schema. POST /pql takes a compiled query
/// and returns a PSSZ response. A request via another app or on a host
/// other than favor.<root> loses the session identity. Only units is a public query field.
/// @auth The http-server service is the only accepted sender. Private fields require an authenticated user on Favor's own host.
/// @param request HTTP request including the host, method, path, headers and binary body. An X-Psibase-Via header makes the query anonymous.
/// @param socket Optional connection handle supplied by the server. Favor does not use it.
/// @param user Optional authenticated account supplied by the server, subject to the host and forwarding checks.
/// @return The query reply or a matching site file. Returns no response when neither handler claims the request.
fn serveSys() {}

/// @type AccountNumber
/// Psibase account identity supplied with a session by the HTTP service. The query client cannot select a different account by supplying an argument.
struct AccountNumber;

/// @type HttpRequest
/// Request passed to Favor by the platform HTTP service.
/// @field host Host name used to determine the network root and validate the Favor origin.
/// @field method HTTP method. Schema reads use GET and compiled queries use POST.
/// @field target Request path and any query string.
/// @field contentType Media type of the request body.
/// @field headers HTTP headers. A forwarded request carrying X-Psibase-Via cannot read private fields.
/// @field body Binary query payload for /pql.
struct HttpRequest;

/// @type HttpHeader
/// An HTTP request or reply header.
/// @field name Case-insensitive header name.
/// @field value Header value supplied as bytes.
struct HttpHeader;

/// @type HttpReply
/// A response from the PQL handler or the site's file handler.
/// @field status HTTP status code.
/// @field contentType Media type of the returned bytes.
/// @field body Encoded schema, binary query result or site content.
/// @field headers Additional HTTP response headers.
struct HttpReply;
