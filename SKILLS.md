# ANTI-CHEAT COMPATIBILITY POLICY

## Purpose

Ensure Gaming Performance operates without interfering with game integrity systems.

This document defines development restrictions and compatibility procedures.

## 1. Security Model

Gaming Performance is an external Windows optimization system.

It must not modify game execution or interfere with security software.

The application must remain transparent to the operating system.

## 2. Riot Vanguard

Official reference:
https://www.riotgames.com/en/DevRel/vanguard-faq

https://support.riotgames.com/en-us/riot/events/third-party-applications

https://support.riotgames.com/en-us/riot/performance/game-memory-access-removed-for-third-party-apps

Rules:

- Never read or write game memory.
- Never inject code.
- Never modify game execution.
- Never manipulate Vanguard.
- Never assume an allowlist exists.
- Never claim guaranteed Vanguard compatibility.
- Use official APIs when retrieving game-related information is necessary.
- Skip unsupported graphics integrations.

Riot's third-party application policies must be reviewed periodically because they can change.

## 3. Other Anti-Cheat Systems

The same conservative approach applies to:

- Easy Anti-Cheat.
- BattlEye.
- FACEIT Anti-Cheat.
- Other kernel-level or user-mode anti-cheat systems.

Do not assume that a method accepted by one anti-cheat is accepted by another.

## 4. Compatibility Classification

Every tested game must have one internal classification:

COMPATIBLE:
Tested using the approved non-invasive integration and no known conflict was observed.

PARTIALLY_COMPATIBLE:
Some optimization subsystems work, while others must remain disabled.

UNVERIFIED:
Insufficient evidence to establish compatibility.

INCOMPATIBLE:
The integration causes a documented conflict or is prohibited.

These classifications describe observed test results. They do not represent official vendor approval.

## 5. Competitive Game Restrictions

For protected competitive games:

- No game memory inspection.
- No hidden gameplay information extraction.
- No automated gameplay actions.
- No game-specific sound enhancement that reveals intentionally obscured information.
- No unauthorized game overlays.
- No process instrumentation.
- No traffic manipulation.

Prefer passive system monitoring and approved system-level operations.

## 6. Failure Handling

If an anti-cheat conflict is reported:

1. Stop the relevant Gaming Performance subsystem.
2. Release its resources.
3. Record a diagnostic event without collecting private game data.
4. Do not retry prohibited operations.
5. Do not change anti-cheat settings.
6. Mark the integration as unverified or incompatible pending investigation.

## 7. Testing

Testing must use legitimate game installations and supported test environments.

Do not:

- Test bypass methods.
- Disable anti-cheat to simulate compatibility.
- Modify anti-cheat binaries.
- Manipulate anti-cheat memory.
- Conceal the application from security software.

A successful launch is not proof of long-term compatibility.

## 8. Warranty of Compatibility

No developer can guarantee that Gaming Performance will never trigger an anti-cheat warning or compatibility block.

Compatibility must be evaluated per game, per integration, and against current vendor policies.

The application must never sacrifice security to achieve compatibility.
