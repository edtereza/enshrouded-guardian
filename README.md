<p align="center">
  <img src=".github/banner.png" alt="Enshrouded Server Guardian protecting players and their progress" width="100%">
</p>

# Enshrouded Guardian

Server-side character management for **Enshrouded dedicated servers**.

Guardian stores a reference copy of each player's character on the server, checks incoming characters against that copy, and provides access controls, first-join resets, backups, structured logs, and JSON character reports.

**This project is exclusively intended for dedicated servers running `enshrouded_server.exe`. It is not a client mod and is not intended for single-player or player-hosted co-op sessions.**

**Public server list:** [guardian.coddafy.com](https://guardian.coddafy.com/)

Repository: [edtereza/enshrouded-guardian](https://github.com/edtereza/enshrouded-guardian)

## Human and AI contributions

Development of this expanded version combines human and AI contributions: parts of the code have been modified with AI assistance, while other parts have been modified directly by a human. This does not change the original authorship credits below.

## Origin and original author

**All credit for the original creation of Enshrouded Server Guardian belongs to Nicolas Ferreira.**

This project began by recompiling and expanding his original
[Enshrouded Server Guardian](https://github.com/nicolasferreiraxn/Enshrouded-Server-Guardian).
It exists only because Nicolas Ferreira created and shared that project first.
His work provides the foundation; our contribution is to extend its features
and maintain this expanded version. We do not claim authorship of the original
project, and its copyright notices and license are preserved.

The original project addressed a shared-server problem: players could import
progress made elsewhere or roll back their local character. That motivation
comes from [Nicolas Ferreira's original README](https://github.com/nicolasferreiraxn/Enshrouded-Server-Guardian#readme).
This version retains that foundation while adding the features below.

## Features

- **Server-authoritative characters:** restore the stored reference when a regular player joins with a different character.
- **First-join reset:** accounts without a stored reference start at level 1 with zero XP, empty inventories, no purchased skills, and starting pants. Appearance is preserved, and the incoming save is backed up before replacement.
- **Optional SteamID64 whitelist:** control which accounts may join.
- **Admin exceptions:** accept an administrator's incoming character as the new server reference, preserving the previous copy.
- **Connection records:** with the whitelist disabled, record each connected player's SteamID64 and Steam display name.
- **Reset announcements and reconnection:** broadcast the configured reset messages and request a non-ban kick after the timed sequence, waiting for the complete reset save to be sent.
- **JSON character reports:** save equipment, inventory, skills, knowledge, validation results, SteamID64 and the Steam display name when available. The GUARDIAN SERVERLIST receives the current server report as structured JSON.
- **English storage:** configuration, technical logs, report fields, and generated filenames use English. The configured in-game announcements remain in Portuguese.
- **GUARDIAN SERVERLIST:** publish server details, player counts, average ping and JSON character reports to the [public server list](https://guardian.coddafy.com/).
- **Release notices:** Guardian checks for stable releases on GitHub. Apply updates manually while the server is stopped.
- **Preserved history:** keep previous reference copies, rejected saves, original first-join characters, and administrator replacement backups.

## Dependencies

### Required to run

| Dependency | Purpose |
| --- | --- |
| Enshrouded Dedicated Server, Windows x64 | The server executable Guardian hooks into. |
| Shroudtopia or Kiln with its Shroudtopia plugin | Loads `mods/guardian.dll` on the dedicated server. |

Players do **not** need EMF, Shroudtopia, or a Guardian client component. The Save Editor application is not required at runtime: the read-only parser and catalogs are bundled into the build.

### Required to compile

- A current stable Rust toolchain with the `x86_64-pc-windows-msvc` target and Cargo.
- Microsoft Visual Studio Build Tools with the C++ toolchain.
- A Windows SDK providing the required headers and libraries.
- For the Shroudtopia adapter, the MSVC C++ compiler used by the `cc` build dependency.

Cargo resolves these dependencies from `Cargo.toml` and `Cargo.lock`:

| Crate | Purpose |
| --- | --- |
| `windows-sys` | Windows APIs, memory hooks, and the release-check HTTP client. |
| `ruzstd` | Decoding Zstandard-compressed character blocks. |
| `serde_json` | Configuration, structured records, reports, and migration data. |
| `cc` | Compiling the Shroudtopia C++ adapter. |

The project uses the static C runtime configuration in `.cargo/config.toml`.

### Optional tools

- **Node.js:** runs `scripts/migrate-storage.cjs` for offline storage and JSON schema migration. It is not required by the running mod.
- **Git:** cloning and contributing to the repository.

## Installation with Shroudtopia

Download `guardian-{version}.zip` from [Releases](https://github.com/edtereza/enshrouded-guardian/releases/latest),
then extract it beside the server executable with
the server stopped. Back up existing DLLs and JSON settings first. This is the
official release channel. All distributed packages are generated by GitHub Actions.
The manual layout below explains the included files.

1. Stop the dedicated server.
2. Install Shroudtopia for the dedicated server.
3. Place the Shroudtopia build at `mods/guardian.dll`, relative to the folder containing `enshrouded_server.exe`.
4. Enable Guardian in the existing `shroudtopia.json`, preserving the other modules:

   ```json
   {
     "mods": {
       "Guardian": {
         "active": true
       }
     }
   }
   ```

5. Copy `templates/guardian.example.json` to `guardian.json` beside the server executable and configure it.
6. Start the server and check `guardian/guardian.log` for `Active (hooks installed)`.

Back up the existing DLL and character data before upgrading. Do not load an older `guardiao.dll` alongside `guardian.dll`.

### Installation with Kiln

With the server stopped, copy the standalone guardian.dll to mods/guardian.dll. The Kiln installation must have kiln/plugins/kiln-shroudtopia.dll. Enable Guardian under mods in kiln/config/shroudtopia/shroudtopia.json, or use the equivalent config within the active profile. Use the standalone DLL with Kiln because the Shroudtopia ZIP also bundles its own loader. On startup, check kiln/logs/kiln.log for Guardian activation.

Back up and remove any legacy Guardian proxy from the old install before migrating. Keep the server's guardian.json and guardian/ directory.

When the host provides `DLLMods/loader.log`, Guardian can mirror console output
there. Check both that log and `guardian/guardian.log` when diagnosing startup.

Legacy deployment-specific installers have been removed. Use the GitHub Actions package.

## Configuration

Guardian creates `guardian.json` beside `enshrouded_server.exe` when missing. At startup and during offline migration, it fills missing settings from the defaults below. Existing settings are preserved. GUARDIAN SERVERLIST assigns the private `serverIngest` and the public `serverId` at registration.

```json
{
  "mode": "enforce",
  "whitelist": {
    "enabled": false,
    "players": []
  },
  "admins": [],
  "serverUrls": [],
  "publication": {
    "enabled": true,
    "publicIps": [],
    "steamConnection": null
  }
}
```

Use complete SteamID64 values **as strings**, for example `"76561199244298543"`.

| Setting | Behavior |
| --- | --- |
| `mode: "enforce"` | Applies character reference and first-join reset rules. |
| `mode: "observe"` | Logs regular character differences without replacing or resetting them. |
| `whitelist.enabled` | When true, only accounts in `whitelist.players` may join, including administrators. Applies in observe mode too. |
| `whitelist.players` | Allowed SteamID64 strings. With the whitelist disabled, connections are recorded without automatically changing this list. |
| `publication.enabled` | Controls publication to GUARDIAN SERVERLIST. Defaults to `true`. |
| `publication.publicIps` | Optional public IPv4 or IPv6 addresses. Defaults to `[]`; see the integration guide for source-IP fallback. |
| `publication.steamConnection` | Optional Steam endpoint object with `ip` and `port`. Defaults to `null`. |
| `serverUrls` | Links published with server metadata. Each entry has a `type` (`tiktok`, `facebook`, `instagram`, `discord`, `whatsapp` or `github`) and an HTTP or HTTPS `href`. |
| `serverId` / `serverIngest` | Public and private UUIDs assigned by the API. Keep the pair when moving the same server. |
| `admins` | SteamID64 strings whose incoming character replaces the server reference, without a first-join reset or reset kick. This does not grant native game administrator permissions. |

Whitelist and admin lists are reloaded on each join. Changing the operating mode requires a restart. Invalid access configuration refuses new joins and records the reason.

The release checker queries the latest published public release of
[edtereza/enshrouded-guardian](https://github.com/edtereza/enshrouded-guardian/releases/latest)
at startup and every 24 hours. Stable version tags publish GitHub-built assets
to Releases, making newer versions discoverable by this checker.
Once a newer release is found, Guardian repeats the console notice
every hour. This informational check does not install updates and logs unavailable checks.

When upgrading from a build that shipped the companion, remove `enshrouded_updater-guardian.exe` from the server root while the server is stopped. The legacy `updates` settings are ignored.

For an established server, start with `mode: "observe"` and review the recorded
differences before enabling enforcement. Observe mode still writes server
reference copies as players progress. Access restrictions and the explicit admin
override remain independent of regular character enforcement.

## Public server list

On startup, Guardian confirms the private `serverIngest` from `guardian.json` with GUARDIAN SERVERLIST. The API returns it with the corresponding public `serverId` or issues a new pair if the private ID is unknown or missing. Guardian saves both IDs before publishing. The site uses only the public `serverId`. The GUARDIAN SERVERLIST administrator must approve each new build's ingest token. If identity confirmation or persistence fails, publication stops for that run and pending reports stay on disk. [GUARDIAN SERVERLIST](https://guardian.coddafy.com/)

Guardian verifies the server identity and ingest approval during startup, then authenticates uploads with the resulting session credential. Any later HTTP 403, including a configuration upload, is recorded in the server log and stops all new publication transfers until restart.

The receiver keeps a private history of `guardian.json`, `livemap.ini` when present, and filtered `enshrouded_server.json` settings. The history preserves Live Map keys and secrets in the private database table. [Publication details](docs/CLUSTER.md)

| Background upload | When | Data |
| --- | --- | --- |
| Server details | Once per startup after ID confirmation | Filtered game settings, builds, loader, active mods, addresses, capacity, password-based access classification, public `serverUrls`, and Live Map availability. |
| Presence | Every 15 seconds | Online and registered player counts, active SteamIDs when resolvable, and average ping. Empty servers report zero online players. Missing ping is left unknown. |
| Character reports | After each server report is saved | Structured JSON with SteamID64, name and save timestamp. Failed deliveries stay queued on disk. |
| Configuration history | At startup and after observed changes | Private revisions of the Guardian and Live Map configs, plus the game config with credentials filtered. |

To opt out, set `publication.enabled` to `false` in `guardian.json` and restart the server. Update a self-hosted receiver and run its database migrations before deploying the DLL. The integration guide includes a complete link example, the authentication sequence, and troubleshooting. [GUARDIAN SERVERLIST publication](docs/CLUSTER.md)

## How the server reference works

Shroudtopia or Kiln loads the Guardian module. The module implements the core character rules through these hooks:

1. A session hook associates the connection handle with the SteamID64.
2. A save-read hook checks the character submitted during entry and applies the
   access, admin and reference rules.
3. Save-write hooks capture the character and knowledge blocks produced by the
   game and refresh the account's server reference.

Before applying a reference, Guardian preserves the incoming character and a
snapshot of the reference used for that decision. After a replacement it reads
the data back and checks the result, recording a failure if the values differ.

The disk copy takes precedence over the cached reference on the next join.
An external edit to the stored character can therefore affect a regular player's
next entry. Admin-list accounts follow the opposite rule: their incoming
character becomes the new reference.

### Reading join decisions

Look for records with `kind: "join"` in `guardian/events.jsonl`. Common `decision`
values are:

| Decision | Meaning in this version |
| --- | --- |
| `first_join` | No server reference exists; enforce mode initializes eligible incoming characters before establishing the reference. |
| `matching` | Incoming character and knowledge blocks match the reference. |
| `replaced` | The stored copy was applied and verified. |
| `difference_observed` | A difference was recorded without applying the regular replacement rule. |
| `replacement_failed` | The replacement could not be verified; inspect the accompanying diagnostics. |
| `outdated_copy` | Continuity protection allows the incoming character because the reference predates a period without Guardian. |
| `whitelist_denied` | The account is not allowed by the enabled whitelist. |
| `admin_client_authoritative` | The admin's incoming character became the server reference. |
| `reset_failed` | Guardian could not safely complete the first-entry reset. |

These English decision names replace the original project's Portuguese names.
The first-join behavior also differs from upstream: enforce mode can reset an
imported character rather than accepting its existing progression as a baseline.

## Storage layout

```text
EnshroudedServer/
├── enshrouded_server.exe
├── guardian.json
├── mods/
│   └── guardian.dll
└── guardian/
    ├── guardian.log
    ├── events.jsonl
    ├── heartbeat.json
    ├── publication-outbox/
    ├── publication-state.json
    └── <steam_id_64>/
        ├── A.bin
        ├── K.bin
        ├── meta.json
        ├── client_save.json
        ├── server_save.json
        ├── history/
        ├── admin-history/
        ├── original-first-join/
        └── rejected/
```

`A.bin` and `K.bin` hold the binary character and knowledge data. The Guardian writes character reports as JSON. `server_save.json` is the report published to the GUARDIAN SERVERLIST, and `client_save.json` contains the incoming data. Both include `steamid` as a string and `steamname` as the available Steam display name or `null`. The existing `steam_id_64` field remains available to other consumers. Previously generated HTML can be kept as historical output.

Storage is keyed by **Steam account**, not by a unique character UUID. Different characters from the same account share that account's reference. Names are display information, not identity keys.

> **Important: switching characters on the same Steam account**
>
> In `enforce` mode, if another character joins using the same SteamID64,
> Guardian applies the character save stored for that account on the server and
> sends it back to the game client. **The local save of the character used to
> join will be overwritten based on the server's reference**, replacing that
> character's own progression. Use a separate Steam account if you need an
> independent server reference. This replacement rule does not apply in
> `observe` mode or to accounts in `admins`, whose incoming character instead
> becomes the new server reference. Copies marked outdated by continuity
> protection also follow the separate refresh rule described below.

### Evidence and recovery

`rejected/<timestamp>_replaced.bin` preserves the incoming character rejected by
the reference rule; `<timestamp>_reference.bin` preserves the reference used at
that moment. Compare that pair, rather than comparing an old rejection against
a reference that has since changed through normal gameplay.

`history/` retains up to ten recent join-time reference snapshots. Admin
replacements and first-entry resets have their own backup directories. To
restore a reference manually, stop the server, back up the current account
directory, and restore a consistent `A.bin`, `K.bin`, and `meta.json` set.
An admin-list account will still replace that restored reference on its next join.

Do not delete an account directory as a routine recovery step: an account with
no reference is subject to this version's first-join reset rules.

## Building and testing

Run from a Windows developer environment with Rust and the MSVC tools available:

```powershell
# Shroudtopia adapter
cargo test --locked --target x86_64-pc-windows-msvc
cargo build --locked --release --target x86_64-pc-windows-msvc
```

Install the compiled `target/x86_64-pc-windows-msvc/release/guardian.dll` in `mods/`.

The optional `scripts/build-shroudtopia.cmd` runs these commands in an MSVC developer environment.

## Templates and migration

- `templates/guardian.example.json`: an example configuration.
- `templates/initial-character/`: the initial character model used for resets.
- `data/save-editor/`: catalogs used to decode JSON reports.

Startup migration handles supported legacy storage names and schemas. Original structured files and historical logs are archived instead of being rewritten as purported translations. Conflicting save-data destinations stop activation to avoid overwriting saves.
If both guardian.json and guardiao.json exist, configuration objects merge
recursively: values in the file with the older last-modified timestamp win,
while missing fields come from the other file. Equal timestamps prefer
guardiao.json. Lists are kept whole, not combined. Legacy keys are normalized
before merging. Both originals are backed up under guardian/legacy-backup/config/merge-<n>/;
only guardian.json remains active. Invalid JSON or non-object roots abort the
configuration migration without changing either original file.

For offline migration, with the server stopped:

```powershell
node scripts/migrate-storage.cjs "D:\path\to\EnshroudedServer"
```

The helper preserves a complete backup outside the active `guardian/` directory.

## Compatibility and validation

Guardian locates core hooks by byte patterns. Optional chat, name-reading, and kick functionality is enabled only on the verified server profiles: PE timestamp `6b0e847b` (image `0x1dfd000`, ECS `0xe195c0`) and legacy `6aeb143e` (image `0x1dde000`, ECS `0xe179c0`). The component getter must encode the expected ECS displacement. A future game update may require new patterns or layout checks; inspect the startup log after updating.

On a divergent build, Guardian may install core hooks only after every required
pattern and call-site check succeeds. It writes a divergence warning to the
native server log, Guardian log and console; extra fixed-layout features stay
disabled. A pattern match alone does not certify the entire new engine layout.

Restoring a copy from an older game build does not itself convert the save. Migration to the current game format depends on the game successfully loading and saving that character. Copies marked outdated after a period without Guardian retain separate protection against stale restoration.

The current automated suite covers parsing, access rules, reset models, message targeting and timing, name lookup, persistence, and migrations. Isolated startup has been checked. The full reset/announcement/kick sequence still requires verification with a connected player; automated tests alone do not establish end-to-end compatibility.

After an update, inspect the latest startup entries rather than assuming that a
running server means Guardian is active. Missing or ambiguous required patterns
disable its enforcement; original game calls remain in place. A divergence
warning means core pattern checks passed or are being attempted, while optional
fixed-layout features remain unavailable.

Guardian uses `heartbeat.json` and world-save timestamps to detect periods when
the server ran without it. Copies marked `OUTDATED` are refreshed from the
incoming character instead of being applied as stale references. Keep the data
directory when upgrading so this continuity information is preserved.

## Scope and limitations

- **Not a general-purpose anti-cheat:** the reference mechanism does not monitor
  or prevent every modification made during a connected session. Changes the
  game accepts and saves can become part of its next reference.
- **Character data, not world rollback:** Guardian's reference files cover the
  character and knowledge blocks. They do not restore terrain, buildings or
  chest contents from a previous world state.
- **Network features:** the release check contacts GitHub. When publication to GUARDIAN SERVERLIST is enabled, Guardian sends server details and JSON character reports as described above.
- **Engine-dependent:** byte-pattern discovery and compatibility guards reduce
  unsupported access; they do not establish that every future game build will
  behave identically.

## License and credits

Distributed under the [MIT license](LICENSE). **Nicolas Ferreira is the original creator** of
[Enshrouded Server Guardian](https://github.com/nicolasferreiraxn/Enshrouded-Server-Guardian).
This repository is a recompilation and feature expansion of his work, not a claim
to its original creation. Existing copyright notices are preserved. Save Editor
parser and asset provenance are documented in [data/save-editor/README.md](data/save-editor/README.md).

The [upstream credits](https://github.com/nicolasferreiraxn/Enshrouded-Server-Guardian#-credits)
also acknowledge brabb3l's [kfc-parser / Enshrouded Mod Loader](https://github.com/Brabb3l/kfc-parser)
and BisectHosting's loader collaboration. Related original-author tools include
the [Enshrouded Save Editor](https://github.com/nicolasferreiraxn/Enshrouded-Save-Editor)
and [Enshrouded Interactive Map](https://github.com/nicolasferreiraxn/Enshrouded-Interactive-Map).

This is an unofficial community project, with no affiliation or official support
from Keen Games.

See the [changelog](CHANGELOG.md) for version history.

## GitHub builds and complete server package

GitHub Actions builds **only the Shroudtopia adapter** on pushes to main, pull
requests and manual dispatch. The guardian artifact contains `guardian.dll`, `guardian-{version}.zip`,
`guardian-{version}-full.zip` and `SHA256SUMS.txt` and is retained for 90 days.
Tags v<version> must match Cargo.toml and automatically publish those same
GitHub-built files to Releases after the build succeeds. Packages are never
compiled locally for distribution.
Automated tests run before packaging; they do not replace in-game testing.

Extract guardian-<version>.zip directly beside
enshrouded_server.exe. It includes mods/guardian.dll, the pinned Shroudtopia
loader, clean JSON defaults, installation notes,
licenses and a hash manifest. Stop the server and back up DLLs and JSON settings
before extracting. Restore/merge your existing settings afterward. No player
saves or game files are included. The loader binaries are from the development
server and verified byte-for-byte against the official Shroudtopia 0.1.1 release,
not compiled by Guardian CI.
Their provenance and hashes are recorded in dependencies/shroudtopia/README.md.

The workflow invokes scripts/package-shroudtopia.ps1; distribution packaging
is restricted to GitHub Actions. Local builds are for development/testing only.
Two ZIPs are built and published together. Choose one:

- `guardian-{version}.zip`: only Guardian/Shroudtopia files; install Microsoft Visual C++ Redistributable x64 separately.
- `guardian-{version}-full.zip`: the same files plus app-local Visual C++ x64 runtime DLLs and their license notice.

Both extract directly into the server root. Each has a file/hash manifest;
SHA256SUMS.txt covers both archives and the standalone guardian.dll.
