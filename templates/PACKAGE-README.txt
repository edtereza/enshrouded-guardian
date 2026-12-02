GUARDIAN - SHROUDTOPIA DEDICATED SERVER PACKAGE

For Windows x64 dedicated servers only. Players need no client mod.

1. Stop the dedicated server before installing.
2. Back up existing mods/guardian.dll, winmm.dll, shroudtopia.dll,
   guardian.json and shroudtopia.json before extracting an update.
3. Extract the ZIP contents directly beside enshrouded_server.exe.
4. On an existing installation, restore/merge your backed-up JSON settings.
   The packaged JSON files are clean defaults, not your existing configuration.
5. Start the server and check guardian/guardian.log for activation/compatibility.

The archive has no enclosing directory. mods/guardian.dll is the Guardian
loading method in this package. Disable any previous Guardian dbghelp.dll proxy
installation before using it. Do not delete another mod's DLL by name alone.

Two archive options are published from the same GitHub build:
- guardian-{version}.zip: only Guardian and Shroudtopia files.
- guardian-{version}-full.zip: the same files plus app-local Visual C++ x64 DLLs.
Install ONE archive. Both extract directly into the server root.

Both include Guardian/Shroudtopia DLLs,
base JSON files, license notices and package-manifest.json with SHA-256 hashes.
Requires Windows 10/Server 2016 or newer, an installed dedicated server and
Microsoft Visual C++ Redistributable x64 (required by Shroudtopia).
Standard ZIP: install Microsoft Visual C++ Redistributable x64 separately.
Full ZIP: includes the app-local Visual C++ runtime and its license notice.
The game, Windows system DLLs and player saves are not included.
Guardian includes the initial-character model and report catalogs in the DLL.
The server writes character reports as JSON under guardian/<SteamID64>/.
server_save.json is the report sent to GUARDIAN SERVERLIST and contains steamid
and steamname. Older HTML reports can be kept as historical files.
No Node.js or Save Editor needed.
Other existing Shroudtopia mods are not enabled by this base config.

Loader provenance and hashes: licenses/shroudtopia-README.md.

Project: https://github.com/edtereza/enshrouded-guardian
Original Guardian creator: Nicolas Ferreira.

GUARDIAN UPDATER
Keep enshrouded_updater-guardian.exe beside enshrouded_server.exe. Guardian starts this
hidden companion at startup; it exits after normal server shutdown. Automatic
download and restart are OFF by default in guardian.json updates settings.
Only Guardian DLL updates are supported; saves/configs/loaders are preserved.
Graceful shutdown is required; no force kill. Shared/missing consoles and
Windows Job Objects may prevent restart. See docs/UPDATER.md in the repository.

GUARDIAN SERVERLIST
Browse servers at https://guardian.coddafy.com/. Guardian publishes by default
after GUARDIAN SERVERLIST confirms its server ID. Set publication.enabled to false in
guardian.json and restart the server to disable publication. See docs/CLUSTER.md
for ingest approval, the data sent and publication diagnostics.
