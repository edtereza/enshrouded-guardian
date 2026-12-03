# GUARDIAN SERVERLIST integration

Guardian publishes data from an Enshrouded dedicated server to [GUARDIAN SERVERLIST](https://guardian.coddafy.com/). Publication is enabled by default and runs in background workers. Set `publication.enabled` to `false` in `guardian.json` and restart the game server to disable it.

## Configuration

`guardian.json` lives beside `enshrouded_server.exe`. Guardian fills in missing defaults at startup and preserves existing values. Merge the following example into an existing file so that it retains its assigned IDs, access lists, and other settings.

```json
{
  "serverUrls": [
    { "type": "discord", "href": "https://discord.gg/example" },
    { "type": "github", "href": "https://github.com/example/server" },
    { "type": "github", "href": "https://github.com/example/mods" }
  ],
  "publication": {
    "enabled": true,
    "publicIps": [],
    "steamConnection": null
  }
}
```

| Setting | Default | Behavior |
| --- | --- | --- |
| `serverUrls` | `[]` | Public links. It accepts multiple entries, including entries of the same type. Types are `tiktok`, `facebook`, `instagram`, `discord`, `whatsapp`, and `github`. Each `href` must be an absolute HTTP or HTTPS URL with a host and no embedded username or password. Guardian skips invalid entries. Save an empty list and restart to remove published links. |
| `publication.enabled` | `true` | Enables the Server List integration. |
| `publication.publicIps` | `[]` | Up to 32 IPv4 or IPv6 addresses. An empty list lets the receiver use the source IP where available. |
| `publication.steamConnection` | `null` | Optional explicit Steam endpoint in the form `{"ip":"198.51.100.11","port":15637}`. The port must be from 1 through 65535. |
| `serverId` | Assigned by the API | Public UUID used for the listing, detail URL, and related records. |
| `serverIngest` | Assigned by the API | Private UUID used to confirm the server at startup. |

The DLL sends links and other server metadata at startup. Restart the server after changing these settings to refresh the public listing. The private configuration history can record a file change before the startup metadata is refreshed.

## Startup, identity, and authentication

1. Guardian waits for server readiness, then sends `POST /api/ingest/server-ingest` over HTTPS with the build token, a fresh UUID v4 `Idempotency-Key`, and `session: true`. It includes the saved `serverIngest` or `null`. Two retries are available for transient errors, using the same key for the same request.
2. The API checks ingest approval and returns the known identity pair or a new pair for an absent or unrecognized private ID. It also returns a session credential. Guardian validates the response and atomically stores `serverId` and `serverIngest` in `guardian.json`. The session credential stays in memory.
3. Guardian sends startup metadata to `POST /api/ingest`. After the receiver accepts it, Guardian starts the presence, character, and configuration workers. All four event types use the session credential in the HTTPS authorization header.

Each new version or clean build generates an ingest token embedded in the DLL. Recompiling in the same build directory can reuse that version's token. The administrator approves the build in the Server List admin panel after its first request. The build token, the API administrator token, and the per-process session credential serve separate purposes.

Keep `serverIngest` to preserve the same listing when migrating an installation. Clear it in a clone to register an independent listing before it starts. If an installation only has a legacy `serverId`, the receiver issues a new pair and the old listing keeps its own history. `guardian/publication-identity.json` from older versions is ignored.

## Published events and visibility

| Event | When | Data |
| --- | --- | --- |
| `server` | At startup, after identity confirmation | Filtered game configuration, Guardian, game and Steam versions, loader and active mods, connection addresses, capacity, access classification, public links, and Live Map availability. |
| `presence` | Every 15 seconds after startup metadata is accepted | Online count, registered account count where available, active SteamID64 list when resolvable, and average ping in milliseconds. |
| `characters` | After each server-side JSON report is saved | SteamID64, available Steam name, save timestamp, and the structured contents of `server_save.json`. Existing unsent reports are recovered at startup. |
| `configuration` | At startup and when a five-second scan detects a change | Complete `guardian.json`, complete `livemap.ini` when present, and filtered `enshrouded_server.json`. The event includes the filename, observation time, and contents. |

### Access and presence

Guardian determines the `access` field before filtering the game configuration. All groups with passwords produce `password` (**RESTRITO**). All groups without passwords produce `open` (**PUBLICO**). A mix produces `partial` (**PARCIAL**). A nonempty legacy `password` represents a protected default group. An unreadable or invalid configuration leaves access unknown. The result describes game passwords. Guardian's SteamID64 whitelist has its own rules.

Presence uses native connections when available and tracked joins and final saves as a fallback. A confirmed empty roster sends zero players and `[]`. An unresolved roster sends `null` for the identity list. A missing or expired ping sample also produces `null`. On Kiln, Guardian matches activation events to registrations to report mod versions when available.

### Configuration history and Live Map

The receiver stores configuration revisions in PostgreSQL, in `server_configuration_history`, linked to the public server UUID. Identical consecutive snapshots are deduplicated. A file deletion is recorded when a previously registered file disappears. Changes between scans can be missed, and revisions awaiting delivery are held in memory while publication remains active.

The private history stores the complete Guardian configuration and Live Map keys and secrets. Database access to these revisions should be restricted. Game passwords and credential fields are filtered recursively before upload. The site displays the regular filtered metadata and character information. It does not expose the private configuration history or `serverIngest`.

The public Live Map URL is handled separately. Guardian prefers the link announced in the current Live Map log, then `PublicUrl` in `livemap.ini`. If neither provides a usable URL, the receiver can use the server IP and reported map port when Live Map is active. The public link excludes query parameters and access keys.

## Deployment and diagnostics

- For a self-hosted receiver, apply the API database migrations before replacing the DLL. `012_ingest_sessions.sql` supports sessions and `014_server_configuration_history.sql` stores private configuration revisions. Server links use the existing server metadata record.
- If startup publication receives `403`, check whether the build's ingest is approved, then restart the game server. An invalid identity or a failed write to `guardian.json` also stops publication for that startup. Consult the game server log and `guardian/guardian.log`.
- If any later event receives `403`, Guardian logs the refused event type and stops new transfers until restart. A request already dispatched may finish. Pending character reports stay in `guardian/publication-outbox`; the acknowledgment cursor is `guardian/publication-state.json`.
- If a link is missing, check `serverUrls` at the root of `guardian.json`, then confirm the loaded DLL version and whether startup metadata was accepted. Use the public `serverId` in site URLs.
