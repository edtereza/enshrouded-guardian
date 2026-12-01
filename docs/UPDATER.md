# Guardian Updater

Guardian 3.2.0 adds a Windows x64 companion for Shroudtopia/Kiln. Install enshrouded_updater-guardian.exe beside enshrouded_server.exe, with Guardian at mods/guardian.dll. Guardian launches it without a window at startup. No runtime script is needed.

The companion tracks a process handle, PID, creation time and executable path. It exits after normal server shutdown without restarting the server. A per-server mutex prevents duplicates. During an update it remains alive, launches the server and monitors the new process. Initially the companion is a child of the server; after an update the new server is its child.

## Configuration

Keep this configuration beside enshrouded_server.exe in guardian.json:

```json
{
  "mode": "enforce",
  "whitelist": {
    "enabled": false,
    "players": []
  },
  "admins": [],
  "updates": {
    "enabled": true,
    "downloadAutomatically": false,
    "restartAutomatically": false,
    "checkIntervalMinutes": 60,
    "countdownSeconds": 30,
    "shutdownTimeoutSeconds": 120,
    "startupTimeoutSeconds": 180,
    "minimumUptimeSeconds": 300,
    "requireAnnouncement": true
  }
}
```

| Setting | Meaning |
| --- | --- |
| enabled | Enables the companion. Enabling after a disabled startup requires a server restart. |
| downloadAutomatically | Periodically downloads compatible stable releases to staging. |
| restartAutomatically | Applies staged releases automatically; requires automatic download. |
| checkIntervalMinutes | Poll/retry interval, 1–1440 minutes. |
| countdownSeconds | Announcement countdown, 5–3600 seconds. |
| shutdownTimeoutSeconds | Graceful shutdown deadline, 10–600 seconds. |
| startupTimeoutSeconds | Guardian hook health deadline, 10–900 seconds. |
| minimumUptimeSeconds | Delay before later automatic applications, 0–86400 seconds. The initial startup pass bypasses this delay after Guardian confirms its hooks are ready. |
| requireAnnouncement | Cancels application if the native chat announcement cannot be acknowledged. |

Automatic download and restart default to false. Enable both for automatic deployment. The companion reloads settings; invalid settings cancel processing and are logged. The existing informational release checker remains independent.

## Manual requests

With the server and companion running, execute from the server directory:

```powershell
.\enshrouded_updater-guardian.exe --request check
.\enshrouded_updater-guardian.exe --request update
.\enshrouded_updater-guardian.exe --request apply
```

check checks without downloading. update requests download and application even when the automatic switches are false. apply requests application of an already staged release. These commands submit a request: consult guardian/updater.log for the result. enabled must be true. Requests target the current PID and creation time.

## Validation and recovery

Only stable releases from edtereza/enshrouded-guardian are accepted. Releases must publish guardian-update.json (protocol 1) and a matching guardian.dll, declaring compatible server builds and minimum companion version. Downloads must match SHA-256 and expose the AMD64 Shroudtopia CreateModInstance factory. HTTPS and hashes provide transport and integrity checks; the manifest is not a separate digital signature.

The companion stages the DLL, announces the restart through Guardian's native chat hook, waits for the countdown, backs up the installed DLL and records a transaction. After graceful shutdown it replaces only mods/guardian.dll and restarts with the original arguments and working directory. A matching process/version health record must confirm installed core hooks.

An unhealthy startup triggers graceful rollback to the verified backup. Failed versions are recorded and not retried automatically. If graceful stopping is unsafe or fails, the companion never force-kills the server or replaces a running server's DLL. Interrupted transactions remain for recovery at the next startup.

Runtime files:

- guardian/updater.log: operation results and refusals.
- guardian/updates/status.json and health.json: process and Guardian state.
- guardian/updates/staging/<version>/ and ready.json: staged release.
- guardian/updates/backups/: previous DLLs.
- guardian/updates/transaction.json: pending deployment/recovery.
- guardian/updates/failed/<version>.json: failed startup marker.

Saves, configurations, Kiln/Shroudtopia and the companion executable are not replaced. A release requiring a newer companion is refused; update that executable manually while the server is stopped. Future GitHub Actions releases must publish the manifest and standalone DLL. Installing this local build does not publish a release.

## Platform and hosting limits

The executable uses the Windows GUI subsystem and opens no visible window. Graceful stopping requires an attachable server console. Shared consoles, Windows Job Objects used by panels/services, or a missing console cause cancellation instead of forced shutdown. Hosting supervisors may impose additional lifecycle restrictions.

On Linux this Windows executable is intended to run in the same Wine/Proton prefix as the Windows server. There is no native Linux companion. Wine/Proton and panel integration have not been validated.

Local automated tests cover configuration, release/DLL validation and rollback safeguards. A simulated Windows server confirmed hidden lifecycle and duplicate prevention. Real updates, player announcements and in-game restarts have not been tested.

With automatic download and restart enabled at startup, the companion immediately checks for a newer release, stages it and applies it after the current Guardian reports ready. The initial pass bypasses minimumUptimeSeconds; startup updates skip the in-game announcement and countdown, while compatibility checks, graceful shutdown and rollback safeguards still apply. Later checks retain the normal uptime/retry delays.

Automatic startup application attempts are recorded in guardian/events.jsonl. Companion operations are written to guardian/updater.log, guardian/guardian.log and the existing enshrouded_server.log under the configured logDirectory. Later/manual updates retain the in-game announcement and countdown.
