# Changelog

*Leia em [português](CHANGELOG.pt-BR.md).*

## 6.6.0 — 2026-12-03

- Accept and publish GitHub links in `serverUrls`.

## 6.5.0 — 2026-12-03

- Publish multiple server links from `guardian.json` as server metadata.

## 6.4.0 — 2026-12-03

- Publish whether dedicated server access is public, restricted or partial based on group passwords and the legacy server password.

## 6.3.0 — 2026-12-03

- Publish a private configuration history for `guardian.json`, `enshrouded_server.json` and `livemap.ini`. Keep complete Guardian and Live Map settings, including Live Map keys and secrets, and retain the existing filtering of game server credentials.

## 6.2.0 — 2026-12-02

- Remove the automatic updater, its default settings and its release assets. Keep informational release checks and manual updates.

## 6.1.0 — 2026-12-02

- Confirm the private server identity at startup and use the resulting session credential for metadata, presence and character reports. HTTP 403 on any upload stops all publication until the server restarts.

## 6.0.0 — 2026-12-02

- Separate the private `serverIngest` used for publication from the public `serverId` used by GUARDIAN SERVERLIST. Confirm or issue both IDs at startup and save them atomically in `guardian.json`.
- Require a receiver that supports the new identity protocol. When upgrading a server that only has a legacy public ID, register a new identity pair and leave its old listing in place.
- Publish individual Steam IDs from tracked sessions when the native presence hook is unavailable.

## 5.2.3 — 2026-12-02

- Validate the ingest during startup. A later HTTP 403 stops every publication worker until restart, logs the rejected transfer in the server log and retains pending reports locally.

## 5.2.2 — 2026-12-02

- Confirm the saved server ID with GUARDIAN SERVERLIST at startup. Keep a recognized ID and atomically persist a replacement for an unknown ID before sending server data.

## 5.2.1 — 2026-12-02

- Reuse the server UUID in `guardian.json`. Request a new UUID only when the field is unset, with a fresh idempotency key shared by retries of that request.
- Validate and atomically save newly issued IDs before publishing server data.

## 5.2.0 — 2026-12-02

- Send the Steam IDs of active native connections in the Guardian Server List presence sample when the complete roster is available.

## 5.1.1 — 2026-12-02

- Publish XP, level and skills when the character's progress is readable and inventory decoding fails.
- Validate partial character reports with an automated regression test.
- Publish the versioned Shroudtopia packages, standalone DLL, updater, update manifest and SHA-256 checksums through GitHub Actions.

## 5.1.0 — 2026-12-02

- Publish Live Map status, TCP port and public URL. Prefer the current startup log, then PublicUrl in livemap.ini. Omit access keys and publish a null URL when unavailable.
- The GUARDIAN SERVERLIST links to Live Map from Active mods, falls back to server IP and map port, and places Players beneath Active mods.
- Validation: 53 Rust tests and 25 GUARDIAN SERVERLIST tests passed. Windows release compiled.

## 5.0.1 — 2026-12-02

- Match Kiln Shroudtopia activation events to the versions in registration messages so active mods such as Live Map include their version in GUARDIAN SERVERLIST.
- Validation: 52 Rust tests passed, including version recovery from the actual Kiln log format and exclusion of deactivated mods. Windows release compiled.

## 5.0.0 — 2026-12-02

- Store character reports as JSON only. Publish the server JSON report as the character data and include steamid and steamname. Preserve the existing steam_id_64 field and use null when the Steam display name is unknown. Stop automatic HTML report and asset generation; existing HTML remains available as history.
- Validation: 51 Rust tests and six Node tests passed. The Windows release compiled. Live delivery was not tested.

## 4.1.1 — 2026-12-02

- Stop all Cluster uploads for the current startup if the server ID request fails or returns no valid ID. Report the reason in the native server log and Guardian log. Retain local character reports for the next startup.
- Validation: 53 Rust tests passed, including refusal to reuse a cached ID after HTTP 403 or an invalid response. Windows release compiled.

## 4.1.0 — 2026-12-02

- Separate startup metadata, 15-second presence with average ping, and saved character JSON into background publication workers. Confirm the cluster-issued ID on every startup and queue saved reports locally until delivery. Include the server configuration with password and credential fields removed, executable versions, observed mods and the mod loader.
- Validation: 53 Rust tests and 13 Cluster tests passed. Windows release compiled. No in-game or production delivery test.

## 4.0.0 — 2026-12-02

- Remove the legacy dbghelp proxy and its crash dump forwarding export. Produce guardian.dll directly as the only Guardian library, for Shroudtopia or the Kiln Shroudtopia plugin. Update GitHub builds and installation instructions.
- Validation: 52 Rust tests passed. The Windows release export table and metadata confirmed guardian.dll, CreateModInstance and removal of MiniDumpWriteDump. No in-game test.

## 3.5.1 — 2026-12-01

- Embed Windows DLL metadata on every build, including file and product versions from Cargo.toml, product and internal names, variant, publisher, copyright, language and project credits. Validate version metadata before producing GitHub packages.
- Validation: 52 Rust tests passed. Windows FileVersionInfo confirmed the resource fields in the compiled Shroudtopia DLL.

## 3.5.0 — 2026-12-01

- Publish online counts every 15 seconds and on observed join or leave, including zero when empty. Run publication in the background and publish character reports as structured JSON. Builds without live connection records use accepted joins and final saves.
- Validation: 52 Rust tests and 11 Cluster receiver tests passed. Windows release compiled. Live player events and PostgreSQL migration were not exercised.

## 3.4.2 — 2026-12-01

- Create guardian.json when missing and fill missing settings from the bundled defaults at startup and during offline migration. Preserve existing values and supported legacy settings.
- Validation: 52 Rust and 4 offline migration tests passed. Windows release compiled.

## 3.4.1 — 2026-12-01

- Save the issued Cluster serverId at the root of guardian.json, preserving other settings. Migrate IDs issued by prior versions before publishing.
- Validation: 51 Rust tests passed, including migration and settings preservation. Windows release compiled.

## 3.4.0 — 2026-12-01

- Enable Cluster publication by default. Generate and embed a per-build ingest token and obtain a durable server UUID from the Cluster before sending snapshots or character reports. Retry ID issuance with the same saved request key. Remove token and server ID from the published configuration.
- Validation: 51 Rust and 9 Cluster tests passed. Windows release compiled. Live enrollment was not exercised.

## 3.3.0 — 2026-12-01

- Add optional Guardian Cluster publication behind publication.enabled, off by default. Publish allowlisted configuration, builds, loader observations, player counts, configured addresses, and new character HTML reports over HTTPS with bounded batches, delivery cursors and retry backoff.
- Validation: 50 Rust tests and three Cluster receiver validation tests passed. Windows release compiled. Live publication was not exercised.

## 3.2.4 — 2026-12-01

- Apply automatic startup updates without an in-game announcement or countdown after hook readiness. Keep announcements for later/manual updates. Mirror companion operations to the Guardian general log and configured native server log; record startup attempts in events.jsonl.
- Validation: Rust tests and release compilation passed; no in-game test.

## 3.2.3 — 2026-12-01

- Report effective Auto update and Auto download states immediately below Mode in the server startup log. Remove the earlier asynchronous settings line; invalid configuration is reported as unavailable.
- Validation: existing 36 library and 12 companion Rust tests passed; release compiled. No in-game test.

## 3.2.2 — 2026-12-01

- Rename the companion executable to enshrouded_updater-guardian.exe in startup, GitHub packages and documentation.
- Apply a newer staged release after startup when automatic download and restart are enabled, without waiting for minimumUptimeSeconds on the initial pass. Wait for matching process/version hook readiness; preserve countdown, graceful shutdown and rollback safeguards. Later attempts retain normal timing.
- Validation: 36 library and 12 companion Rust tests passed; startup readiness rejects stale process/version and unready hooks. Release compiled. No in-game test.

## 3.2.1 — 2026-12-01

- Log the companion, automatic download and automatic restart states at server startup, including when the companion is disabled. Automatic actions are reported disabled when the companion is disabled.
- Validation: release compilation and existing Rust tests passed. No in-game startup test.

## 3.2.0 — 2026-12-01

- Add a hidden Windows companion updater for Shroudtopia/Kiln, tied to server identity and lifecycle, with configurable staging, native chat countdown, graceful restart, verified backups, startup hook health checks and rollback. Automatic download and restart default to false; no force kill.
- Validate official stable manifests, server build, companion minimum version, SHA-256 and Shroudtopia DLL exports. GitHub packages include the companion and publish the update manifest. Saves, configurations and loaders are preserved.
- Validation: 36 library and 11 companion Rust tests passed, including safe defaults, release/export validation and refusal to overwrite a running unhealthy server during rollback. Release compilation passed. A simulated Windows server confirmed hidden lifecycle, duplicate prevention and exit without restart. No real update/in-game or Wine/Proton runtime test.

## 3.1.3 — 2026-12-01

- Synchronize the native reader's appearance-only result discriminator after replacing character data, so a new character receives the full server copy instead of wrapping it in a second S2BH header. Preserve references when an outgoing nested-header save is detected; reject joins with a nested-header reference or a failed replacement.
- Validation: 32 Rust tests passed, including fresh/full format-discriminator changes, error-result preservation and nested-header detection. Native reader/caller disassembly confirms the result payload at +8 is inverted into state+0x14c. Release DLL compiled; no in-game confirmation of this fix.

## 3.1.2 — 2026-12-01

- Support server build 6b0e847b (SizeOfImage 0x1dfd000). Validate the ECS displacement encoded in the component getter and use its verified world guard 0xe195c8 for character-name reads instead of the previous build's 0xe179c8. Keep legacy 6aeb143e support, pattern discovery and fail-closed guards for unknown/mismatched layouts.
- Validation: 30 Rust tests, 5 Node tests, the offline scanner/profile check against the synchronized 6b0e847b executable and the Shroudtopia DLL metadata check passed. Inspected static witnesses for connection, singleton, chat and kick layouts; documented evidence in docs/COMPATIBILITY-6b0e847b.md. No in-game test.

## 3.1.1 — 2026-11-24

- At startup, mark persisted character copies offline by changing stale meta.json final=0 to final=1 before hooks are installed. Preserve character bytes, knowledge, save timestamps and unrelated metadata. Periodic saves from connected players restore their online status normally; log metadata failures.
- Validation: 28 Rust tests passed, including restart presence reset, metadata/timestamp and binary preservation, invalid metadata, idempotence and a new periodic-save/restart cycle. Release DLL compiled; no in-game test.

## 3.1.0 — 2026-11-20

- Character sheets now reference shared, versioned guardian/assets/<version>/ files for CSS, JavaScript, catalogs, UI artwork and item images. HTML retains only the current character data and works over file:// without fetch.
- Assets are generated once per version on the save worker; offline regeneration uses the same structure. Keep the assets folder when copying sheets. Existing generated standalone sheets remain valid until regenerated.
- Shared catalog paths support authenticated Live Map serving. Local validation: 27 Rust tests, 5 Node tests, 12 Live Map C++ tests and isolated HTTP checks passed (sheet, CSS, JS, images, key enforcement, caching and traversal). No in-game test.

## 3.0.9 — 2026-11-20

- Resolve guardian.json/guardiao.json coexistence by recursively merging normalized configuration keys. Older last-modified values win (legacy file wins ties); arrays remain whole.
- Back up both originals separately before replacing guardian.json and retiring guardiao.json. Existing runtime migration backups are not overwritten. Accept UTF-8 BOMs; malformed JSON/non-object roots leave both originals unchanged.
- Offline migration follows the same precedence and no longer overwrites one config backup with the other. Local automated validation: 26 Rust tests and 4 Node tests passed, including precedence, aliases, backups, idempotence and invalid inputs. No in-game test.

## 3.0.8 — 2026-11-20

- GitHub builds/releases provide guardian-{version}.zip (Guardian/Shroudtopia only) and guardian-{version}-full.zip (also includes app-local Visual C++ x64 runtime and notice).
- Both archives have independently validated file lists, hashes and manifests; SHA256SUMS.txt covers both and guardian.dll.
- Automated tests/package checks run in GitHub Actions; no gameplay change or new in-game test.

## 3.0.7 — 2026-11-20

- Removed Microsoft Visual C++ runtime DLLs and their notice from the server ZIP. Only Guardian/Shroudtopia files, base configs, installation notes, licenses and hash manifest are packaged.
- Packaging validates an explicit file allowlist and ZIP entries/hashes. Documented Visual C++ Redistributable x64 as a separately installed Shroudtopia prerequisite.
- GitHub Actions performs automated tests and package validation; no in-game change or new in-game testing.

## 3.0.6 — 2026-11-20

- Artifact name is guardian; the complete server archive is named guardian-{version}.zip. Packages are built exclusively in GitHub Actions, retained as artifacts for 90 days and automatically published to Releases for matching version tags.
- Removed obsolete deployment installers and machine-specific build paths. Verified bundled loader hashes against official Shroudtopia 0.1.1.

- GitHub Actions now tests/builds only the Shroudtopia adapter and packages guardian.dll, a root-extractable server ZIP and SHA-256 checksums. Version tags are checked against Cargo.toml.
- ZIP includes pinned existing Shroudtopia loader binaries, app-local Visual C++ runtime, clean base configuration, notices and a verified file manifest. Loader provenance is documented.
- Removed the example player snapshot from the embedded HTML template.
- Local automated tests and archive hash verification; no new in-game or GitHub-hosted run claimed.

## 3.0.5 — 2026-11-20

- Server HTML reports are now named server_save.html. Updated generation, offline helper, documentation and migration of previous character.html/personagem.html reports.
- Automated persistence and migration checks cover the new filename; no gameplay change.

## 3.0.4 — 2026-11-20

- Separated core pattern validation from extra fixed-layout compatibility. A divergent server build may install core hooks only when all required patterns and call-site checks pass.
- Divergent builds emit a warning in the server's own log, Guardian log and console. Fixed-layout chat, character-name and kick features stay disabled on unverified builds.
- Callback guards bypass Guardian memory access when hooks are disabled or installation fails, retaining original game calls. Automated guard/disabled-pointer tests; no unverified-build in-game validation is claimed.

## 3.0.3 — 2026-11-20

- Update checks and release download notices now target edtereza/enshrouded-guardian. Startup branding and issue links use the same repository; upstream credits remain intact.
- Parse release responses as JSON, ignore draft/prerelease payloads and report when no release can be read instead of silently implying success. Existing checkUpdates switch and polling intervals remain unchanged.
- Automated repository/response/version-comparison coverage. No GitHub release is created or published by this change.

## 3.0.2 — 2026-11-20

- Grouped models under templates/: save-viewer.html, guardian.example.json and initial-character/A.bin and K.bin. Updated build, migration and documentation references without changing model contents.
- Rebuilt and ran automated checks for the new paths; gameplay behavior unchanged.

## 3.0.1 — 2026-11-20

- Fixed remaining Portuguese source diagnostics, including hook scanner errors. Removed obsolete translations and the translation selector that already returned only English.
- Renamed modules to access.rs, scan.rs, updates.rs, continuity.rs, state.rs, install.rs and logging.rs; updated references and imports. User-requested Portuguese chat announcements and legacy migration names are preserved.
- Follow-up correction to 3.0.0 English storage standardization. Automated checks run for this delivery; no additional connected-player validation.

## 3.0.0 — 2026-11-20

- English storage names and schemas: guardian.json, guardian.log, events.jsonl, heartbeat.json, client_save.json and server_save.json, character.html, history, admin-history, original-first-join, rejected and OUTDATED.
- English structured fields, decisions, events and technical diagnostics. Startup migration preserves original structured data and historical logs under legacy-backup. Binary saves and player-provided names remain unchanged.
- English standalone save-viewer.html. Shroudtopia module renamed Guardian and installed as guardian.dll. User-requested Portuguese chat announcements remain unchanged; technical logs record the announcement event in English without repeating its text.
- Updated scripts and documentation. Breaking path/schema changes with data-preserving migration and conflict refusal.

## 2.3.0 — 2026-11-20

- Whitelist now uses `players`; legacy `steamIds` remains a fallback when `players` is absent.
- Storage now uses `guardian/`. Startup renames the legacy directory without discarding files; if both directories exist, activation stops to avoid overwriting saves.
- Updated examples, documentation and Windows scripts. Automated migration preservation/conflict coverage; in-game validation pending.

## 2.2.0 — 2026-11-20

- With the whitelist disabled, every accepted connection records SteamID64 and Steam display name in the console, guardiao.log and the `conexao_sem_whitelist` event in registro.jsonl, including reconnects and admins. Lists are not modified.
- Names come from the native join event on the supported build. Unreadable names are marked unavailable and control characters are removed. Automated validation; an in-game check is still pending.

## 2.1.0 — 2026-11-20

- Optional SteamID64 whitelist in `guardiao.json`, reloaded on each join. Disabled by default; when enabled, applies to everyone including admins and observe mode. Invalid configuration refuses new joins and logs the reason.
- Admin list makes the incoming character authoritative without first-join resets or reset kicks. Previous files are preserved in `admin-historico/`; write failures refuse entry and attempt to restore the previous files.
- Empty-by-default configuration example and documentation. Automated access-policy and admin persistence/backup tests; real in-game joins still need verification.

## 2.0.0 — 2026-11-18

- **Behavior change:** accounts without a stored server copy receive a level-1, zero-XP character, preserving appearance, with empty inventories, no purchased skills and only starting pants. The received character is backed up before replacement; failures refuse entry and log the reason.
- Global reset announcements at 5 seconds after login and 1 second later, followed 5 seconds later by a native kick without a ban, waiting for the complete reset save to be sent.
- Real character-name lookup with a generic fallback, connection-generation checks and timer cancellation. These hooks are enabled only on the verified server build.
- **Behavior change:** previous-build copies can be restored again; migration depends on the game loading and saving them. Copies predating periods without Guardian retain their exception.
- Read-only Save Editor parsing, separate client/server JSON reports and automatic per-Steam-account static `personagem.html`, with embedded item/UI artwork, equipment, backpack, skills and knowledge.
- Shroudtopia loader integration and a global first-join announcement.
- Consolidates local changes that still reported 1.1.0. Validation: 14 automated tests and isolated server startup; the full player reset/announcement/kick sequence still needs an in-game check.
- Future delivered changes increment the version using SemVer; identical rebuilds keep their version.

## 1.1.0 — 2026-11-04

### Game updates, without losing progress

- **Works on the November 2026 game update (build 1285601)** with no rebuild: the hooks are found by
  byte pattern, as in October.
- **Never rolls a player back.** If the hooks can't be installed, the guardian says so and marks every
  stored copy as outdated; when it works again, it refreshes each player's copy instead of restoring an old one.
- **Notices when the server ran without it.** It writes a heartbeat every minute (`guardiao-dados/ativo.json`);
  if the world was saved long after the last one (DLL removed, hooks missing), copies are marked the same way.
- **A copy from another game version is never used to replace a character.** Each copy now records the
  server build that wrote it; on the first join after a game update, the current character is kept and the
  copy is refreshed. Copies made by 1.0.0 have no build, so each player's first diverging join after
  upgrading is accepted once.
- **History:** the last 10 copies of each player are kept in `historico/`, ready to be put back by hand.

### A guardian you can see

- **Console messages for everything:** load, mode, players connecting, each join decision, saved copies,
  warnings and errors — with the character size before and after when something differs.
- **Boot banner** shown once the world has loaded, so it doesn't get lost among the game's boot lines.
  Hook addresses go only to `guardiao.log`.
- **BisectHosting:** its panel shows `DLLMods/loader.log` but not the server output, so the guardian now
  also appends its lines there. Installing on BisectHosting (upload to `DLLMods/`) is documented.
- **English by default**, Portuguese with `"idioma": "pt-BR"` (or `"language"`) in `guardiao.json`, which
  also accepts `{"mode": "observe"}` besides `{"modo": "observar"}`.
- **When it can't hook in,** it says clearly that it's OFF, that nothing is changed, and how to report it.

### New version notice

- Checks GitHub for a newer guardian on boot and then every 24 hours. When there is one, a framed notice
  appears in the console and is repeated every hour; the checks stop, since the guardian already knows.
- It never downloads anything and sends nothing about your server. Turn it off with `"checkUpdates": false`.
  This is the guardian's only network request.

## 1.0.0 — 2026-10-24

First release: the dedicated server keeps its own copy of each player's character and knowledge and puts it
back when someone joins with a different one, with the rejected save kept as evidence, an observe mode,
verified replacements and hooks found by byte pattern.
