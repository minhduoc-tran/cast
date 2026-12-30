# API Client for Cast

API Client runs on Apple Silicon with macOS 13 or later. Open **API Client**
from Cast. The launcher also has **Open API Project**, **Import cURL Request**,
**Send HTTP Request**, **Run GraphQL Query**, **Connect WebSocket** and
**Invoke gRPC Method**.

## Work in a project

1. Press **⌘O** to choose a source folder. Reopening the same folder returns
   to its workspace. Use the project menu for standalone projects, renaming,
   switching, or linking a moved folder. Linking never writes to the repository.
2. Press **⇧⌘E** and add local variables, one per line. For example, set
   `baseUrl=http://localhost:8080` and `userId=42`. Use the plus or the copy button
   to create another environment. **Save and Use** selects it. The menu at the top right
   switches environments. Stop live connections before switching.
3. Enter `{{baseUrl}}/users/{{userId}}` in an HTTP tab. Use the table for
   individual params and headers, or the text button beside the tabs to paste lines. Placeholders
   are substituted literally in URLs, params, headers, bodies, GraphQL variables,
   operation names and RPC methods. Missing variables stop the request.
4. Press **⌘S** to save the request in a folder such as `Accounts/Users`.
   Future saves update it. Use **⇧⌘S** for a copy. Right-click a folder or
   request to rename or move it. Favorites, filter and history are project-specific.
5. Use **⌘T** for an HTTP tab, the word before the address for any protocol, **⌘W** to close a tab,
   and **⌘F** in a text editor to find text. Drag a tab to move it. Switching projects preserves
   drafts in memory. Saved tabs reopen after quitting. Unsaved edits do not.

## Chain requests

In **Tests** on the login request, write one rule per line. For a response
with a nested access token, use the following rules.

```text
status 200
json data.active=true
capture token=data.access_token
```

Other rules include `contains welcome`, `json users.0.id=42` and `status OK`
for gRPC. JSON checks compare scalar values as text. A successful response
that passes all rules writes captures to session secrets. For the next request
check **Auth → From a variable** and enter `token`. Other header
templates can use `X-API-Key: {{apiKey}}`. Secrets override local variables.

The play button below the list opens **Run Requests**. It sends the saved versions in selection order. Check the environment
and endpoints before running, especially for write operations. Choose a
folder before selecting requests. Stop on failure is enabled initially.
Click a result for checks and the first 8,192 characters of its response.
WebSockets are interactive and excluded from runs.

## Bring in existing endpoints

- **Import** reads Cast collections, Postman v2 JSON (folders, URL, headers,
  raw bodies and GraphQL) and OpenAPI or Swagger JSON. Postman scripts, auth
  configuration and environment files are ignored. Unsupported body modes are
  skipped. Each import adds copies. Review variable references before sending.
- OpenAPI creates HTTP templates grouped by tag, with path placeholders,
  required inline query/header parameters and inline JSON body examples.
  Set `baseUrl` yourself. There is no YAML parser or external reference loading.
  The Import menu offers common spec filenames in the project root and docs.
- **⇧⌘I** imports literal curl commands including quoted URLs, headers,
  methods and raw data without executing a shell. Unsupported options such
  as file uploads are rejected. **… → Copy as cURL** copies an HTTP
  template with common credential fields omitted.
- Use the export button to write a portable Cast collection to a file, e.g.
  `cast-requests.json` in a repository. This is an explicit snapshot of saved
  requests. Environment values, history and absolute proto paths are omitted.
  A proto inside the source folder is saved relative to it.

## Send a request

Use **⌘Return** to send or connect and **⌘.** to cancel or disconnect.
**… → Timeout** sets the request timeout and the WebSocket connection timeout.
The response is beside the request. Drag the line between them to resize it.
The word before the address chooses the HTTP method or another protocol.

| Protocol | How to use it |
| --- | --- |
| HTTP | Pick a method and enter an HTTP or HTTPS URL. Params accepts one unencoded `key=value` per line. Body accepts raw text. Valid JSON gets a JSON content type unless you supply one. Redirects are shown as responses. |
| GraphQL | Enter an HTTP or HTTPS endpoint and write a query or mutation. Variables takes a JSON object. Supply the operation name when the document contains several operations. GraphQL errors are flagged even on HTTP 200. |
| WebSocket | Enter a `ws://` or `wss://` URL and connect. Send text or JSON messages. The session shows the last 100 messages within a rolling size limit. Incoming binary frames appear as Base64. |
| gRPC | Enter `host:port` and click the lock to use TLS for a secure endpoint. Click **Discover** and choose a method, or enter `package.Service/Method`. Enter a JSON message and send. For servers without reflection use **Load .proto**. Imports resolve relative to that file's directory. For streaming calls, enter a sequence of JSON messages before sending. Output arrives until the call completes, is cancelled or reaches the timeout. |

Headers and gRPC metadata accept one `Name: value` per line. **Auth** adds a
bearer token. Use HTTPS, WSS or TLS for private data. The request limit is
16 MiB of serialized input. HTTP responses, gRPC output and individual socket
messages have a 4 MiB display limit. The app shows JSON as formatted text
and also provides the raw response and headers. It does not execute returned HTML.

## History and saved requests

History keeps up to 50 request templates per project in memory until cleared or the app quits.
Click an item to reload it without sending it. Use **⌘S** to save a named
request. Right-click a saved item to remove it.

Saved requests and local variables are plain text in
`~/Library/Application Support/Cast/API Client/requests-projects.json`. Version 1.0 requests are loaded into Personal from the original file on first use. The original file stays untouched. The literal Auth token
and Authorization, Proxy-Authorization, Cookie, X-API-Key and API-Key headers
are excluded unless the header uses a supported variable reference. Session secrets stay in memory. Remove secrets from URLs, bodies, variables and custom headers
before saving. Saving does not store responses.

## Build and checks

The app bundles its network helper, so end users need no Go toolchain or
external gRPC executable. Building from source needs the Xcode Command Line
Tools and Go 1.24.1 or later. The first Go build downloads pinned modules.

```sh
./test.sh
../build.sh api-client
```

Tests cover project switching, persistence, imports, variable resolution, capture and collection runs. They start temporary loopback servers for HTTP, GraphQL, WebSocket and
gRPC. The gRPC tests cover reflection and loading a local schema. The helper
uses grpcurl, grpc-go and Gorilla WebSocket. License notices ship in
`Contents/Resources/ThirdPartyNotices.txt`.
