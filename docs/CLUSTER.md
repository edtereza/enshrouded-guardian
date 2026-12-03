# Publishing to GUARDIAN SERVERLIST

Browse the public server list at [guardian.coddafy.com](https://guardian.coddafy.com/).

Publication is enabled by default. Set publication.enabled to false in guardian.json and restart the server to disable it. Each build generates a cryptographically random ingest token and embeds it in the DLL. Recompiling in the same build directory reuses that version's token. A new version or a clean build generates a new one. Approve the new ingest in the GUARDIAN SERVERLIST admin panel after its first request. Treat the embedded token as a build identifier because it can be extracted from the DLL. The admin token is separate.

After the server is ready, Guardian sends `serverIngest` from `guardian.json` and `session: true` to `POST /api/ingest/server-ingest`, authenticated with the build token. It sends `null` when the private ID is missing or empty. The API returns the private `serverIngest`, the public `serverId` and a session credential. If the private ID is unknown or missing, the API issues a new pair of UUID v4 values. Guardian validates the response and atomically saves the IDs before publishing. It keeps the session credential in memory. Each startup uses a fresh UUID v4 idempotency key and reuses it for up to two retries of the same request.

`serverIngest` is private and is sent only during startup confirmation. The website uses `serverId` for links, history and public responses. The receiver binds the session credential to the public ID during startup.

To assign an independent identity to a cloned server, clear `serverIngest` in the clone before starting it. An installation with only the legacy `serverId` receives a new pair on its first startup. Existing records and URLs remain under their old ID. The old `guardian/publication-identity.json` file is ignored. An invalid configured private UUID, unsuccessful issuance or failed configuration write stops network publication for that startup and logs the reason. Character reports remain queued locally.

Guardian validates ingest approval during the startup ID request. If a subsequent metadata, presence or character request returns HTTP 403, Guardian records the rejected transfer in the native server log and stops all new transfers until the next server startup. Reports awaiting acknowledgment remain queued locally.

Three background workers use `/api/ingest` with the session credential in the HTTPS authorization header. The event body contains its kind and data.

| Kind | When | Contents |
| --- | --- | --- |
| server | Once per startup, after server readiness and server ID confirmation. Delivery errors other than HTTP 403 retry. | Dedicated server configuration, executable build, game revision, executable file version when present, Steam and Guardian builds, loader, observed mods, addresses and capacity. |
| presence | Every 15 seconds after startup metadata is accepted. | Connected player count, active SteamID64 list when available, registered accounts and average ping in milliseconds. |
| characters | As each server-side JSON report is saved. | SteamID64, name, save time and the exact structured contents of server_save.json. The report includes steamid and steamname. steamname is null when the server does not know the Steam display name. Existing unsent reports are recovered at startup. |

Password and credential fields are removed recursively from the dedicated server configuration before it is serialized for upload.

Presence uses live connections when available and accepted entries/final saves as a fallback. `onlinePlayerIds` contains SteamID64 strings when the native sample or the fallback resolves every tracked connection. A confirmed empty roster sends zero players and `[]`. An unavailable roster sends `null`. Ping is averaged from the most recent complete game session sample for remote machines. Missing or expired ping measurements are sent as null. Mod names are based on loader observations. On Kiln, Guardian matches activation events to mod registration entries to report their versions. Unavailable versions are left unknown.

Pending saved reports are kept under guardian/publication-outbox until GUARDIAN SERVERLIST acknowledges delivery. The delivery cursor lives in guardian/publication-state.json. An outage in the report worker does not hold up the presence worker.

Deploy the GUARDIAN SERVERLIST receiver and its session migration before replacing the Guardian DLL. The receiver still accepts the Guardian 6.0 publication protocol during the update.

Live Map appears as a link in Active mods when enabled. Guardian prefers the URL announced in the current Live Map log, then checks PublicUrl in livemap.ini. It sends null if neither source provides a URL, along with the map TCP port. GUARDIAN SERVERLIST then uses the server IP and map port. The link opens in a new tab without access keys or other query parameters.
