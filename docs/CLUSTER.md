# Publishing to GUARDIAN SERVERLIST

Browse the public server list at [guardian.coddafy.com](https://guardian.coddafy.com/).

Publication is enabled by default. Set publication.enabled to false in guardian.json and restart the server to disable it. Each build generates a cryptographically random ingest token and embeds it in the DLL. Recompiling in the same build directory reuses that version's token. A new version or a clean build generates a new one. Approve the new ingest in the GUARDIAN SERVERLIST admin panel after its first request. Treat the embedded token as a build identifier because it can be extracted from the DLL. The admin token is separate.

After the server is ready, Guardian makes one request per startup to confirm its UUID with /api/ingest/server-id using a persistent idempotency key. The UUID is saved as the top-level serverId in guardian.json before sending server data. Keep guardian/publication-identity.json with the same instance so restarts recover its assigned ID. If the request fails or returns no valid ID, Guardian stops all network publication for that startup and logs the reason in the game server log, the server console and guardian/guardian.log. Character reports can still queue locally for the next startup.

Three background workers use the same authenticated HTTPS endpoint, /api/ingest, with separate message kinds.

| Kind | When | Contents |
| --- | --- | --- |
| server | Once per startup, after server readiness and server ID confirmation. Failed attempts retry. | Dedicated server configuration, executable build, game revision, executable file version when present, Steam and Guardian builds, loader, observed mods, addresses and capacity. |
| presence | Every 15 seconds after startup metadata is accepted. | Connected player count, registered accounts and average ping in milliseconds. |
| characters | As each server-side JSON report is saved. | SteamID64, name, save time and the exact structured contents of server_save.json. The report includes steamid and steamname. steamname is null when the server does not know the Steam display name. Existing unsent reports are recovered at startup. |

Password and credential fields are removed recursively from the dedicated server configuration before it is serialized for upload. The Guardian configuration file and the ingest token are not included in the payload. The token is used in the HTTPS authorization header.

Presence uses live connections when available and accepted entries/final saves as a fallback. An empty server sends zero players. Ping is averaged from the most recent complete game session sample for remote machines. Missing or expired ping measurements are sent as null. Mod names are based on loader observations. On Kiln, Guardian matches activation events to mod registration entries to report their versions. Unavailable versions are left unknown.

Pending saved reports are kept under guardian/publication-outbox until GUARDIAN SERVERLIST acknowledges delivery. The delivery cursor lives in guardian/publication-state.json. An outage in the report worker does not hold up the presence worker.

Deploy the GUARDIAN SERVERLIST receiver with support for the three message kinds before replacing the Guardian DLL.

Live Map appears as a link in Active mods when enabled. Guardian prefers the URL announced in the current Live Map log, then checks PublicUrl in livemap.ini. It sends null if neither source provides a URL, along with the map TCP port. GUARDIAN SERVERLIST then uses the server IP and map port. The link opens in a new tab without access keys or other query parameters.
