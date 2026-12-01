# Dedicated-server build 6b0e847b

Validated offline on 2026-12-01 for Guardian 3.1.2. This is not an in-game test.

Executable: enshrouded_server.exe, AMD64 PE32+, SizeOfImage 0x1dfd000.
SHA-256: D6037FD60049A7F4A596F8D5015441E27FFA8D607893ED57231D8CB1C08A3605.

The actual Guardian scanner found unique join (RVA 0x71a60f), outgoing save
(0x73a9e3 / 0x73ca4c) and session (0xa09d35) hook sites. Chat, receive/kick,
and component-reader patterns also matched. No engine code was executed.

Static instruction witnesses inspected in the new executable:

| Contract | Witness RVA | Result |
|---|---|---|
| ECS storage displacement | 0x65294f, lea rdi,[rdx+0xe195c0] | Changed from 0xe179c0 |
| World guard byte | 0x5f4723, movzx ecx,byte ptr [rbx+0xe195c8] | Changed from 0xe179c8 |
| Singleton pointer/count | 0x6825da / 0x6825cf | Still 0x7462d0 / 0x7462d8 |
| Singleton entry stride/hash/value | 0x68248e / 0x682565 / 0x68255a | Still 0xe8 / 0xa0 / 0xa8 |
| Server connection stride/base | 0x7c9288 / 0x7c9293 | Still 0x148 / 0x1e0; rsi server, r14 connection |
| Connection peer/account/name | 0x7c92dd / 0x7ca36a / 0x7c9f69 | Still +4 / +0x48 / string at +0x20 |
| Native chat pointer | 0x7ca35a | Still server +0x60 |
| Chat queue tail/read mask | 0x926654 / 0x926689 | Still +0x1c8 / +0x20 |
| Chat reader accounting | 0x926666 and following reader updates | Same +0x17 aligned message accounting and 12-byte reader stride |
| Native kick arguments | 0xa148bc / 0xa14931 | Machine in edx, ban byte in r8b |

Guardian now requires the recognized timestamp, matching image size and matching
ECS displacement extracted from the unique component reader before enabling
fixed-layout features. The character-name helper receives the appropriate world
guard for the selected profile. The legacy 6aeb143e profile remains supported.
Unknown or mismatched profiles keep fixed-layout features disabled. Native name
lookup still checks connection/account identity, bounds and the string's FNV ID.

Automated tests cover both name-reader world guards (including busy worlds),
profile mismatches and missing/ambiguous/truncated component-reader witnesses.
Live message delivery, player-name lookup and kick behavior require an in-game
confirmation after restarting with the new DLL.
