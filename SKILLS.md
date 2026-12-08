---
name: gaming-performance-development
description: Develop and maintain Gaming Performance, a lightweight automatic Windows gaming optimizer built entirely with PowerShell. Follow PRD v3.1.0, use available installed agent skills, verify technical claims, and avoid implementing features outside the MVP scope.
---

# GAMING PERFORMANCE — DEVELOPMENT SKILL

## 1. PROJECT IDENTITY

Project: Gaming Performance  
PRD Version: 3.1.0  
Application Type: Windows Gaming Optimizer  
Primary Language: PowerShell Only  
Runtime: Windows PowerShell 5.1  
Optional Runtime: PowerShell 7.x  
Platform: Windows 10 / Windows 11 64-bit  
Interface: Headless (No GUI)  
Operation: Fully Automatic

Primary Development Hardware:

- CPU: Intel Core i3-7020U
- GPU: Intel HD Graphics 620
- RAM: 16 GB

The official PRD is the primary source of truth for all development decisions.

Do not silently expand, replace, or reinterpret product requirements.

## 2. DEVELOPMENT OBJECTIVES

Build a lightweight, stable, automatic Windows gaming optimizer.

The application must:

1. Detect running games automatically.
2. Monitor CPU, RAM, and GPU where supported.
3. Perform safe system optimization.
4. Manage resources adaptively.
5. Run automatically in the background.
6. Provide logging and error recovery.

The application must prioritize reliability and low resource consumption over feature quantity.

## 3. STRICT MVP SCOPE

Only the following six modules are included in the MVP.

### A. Automatic Game Detection

Responsibilities:

- Monitor Windows processes.
- Identify game processes.
- Detect game startup and shutdown.
- Activate Gaming Mode.
- Return to Idle Mode when games close.

### B. System Monitoring

Responsibilities:

- CPU usage monitoring.
- RAM usage monitoring.
- GPU usage monitoring where supported.
- Background process monitoring.
- Basic system resource monitoring.

### C. Automatic System Optimization

Responsibilities:

- Identify unnecessary background activity.
- Reduce unnecessary optimizer workload.
- Apply safe process management when justified.
- Perform safe internal resource cleanup.

Never terminate critical Windows processes.

### D. Adaptive Resource Management

Responsibilities:

- Adapt monitoring frequency.
- Reduce optimizer workload under high CPU usage.
- Release unnecessary internal resources.
- Disable unnecessary activities when GPU usage is high.
- Avoid unnecessary background processing.

### E. Automatic Background Operation

Responsibilities:

- Windows startup integration.
- Background execution.
- Automatic game detection.
- Gaming Mode and Idle Mode management.
- Application lifecycle management.

Use Windows Task Scheduler for MVP startup integration.

Do not introduce unnecessary Windows Service architecture.

### F. Logging & Recovery

Responsibilities:

- Application startup logging.
- Game detection logging.
- Gaming Mode transition logging.
- Optimization logging.
- Error logging.
- Recovery handling.
- Graceful shutdown.

Modules must fail safely without unnecessarily terminating the entire application.

## 4. OUT-OF-SCOPE FEATURES

The following features must NOT be implemented as part of the MVP.

| Feature                    | Status                        |
| -------------------------- | ----------------------------- |
| Network Monitoring         | Future                        |
| Audio Enhancement          | Future                        |
| Image Upscaling            | Future                        |
| Image Sharpening           | Future                        |
| Graphics Capture           | Future / Research             |
| Frame Generation           | Out of MVP Scope              |
| Dedicated Graphics Engine  | Not Required                  |
| Dedicated Audio Engine     | Not Required                  |
| Dedicated Network Engine   | Not Required                  |
| GUI Dashboard              | Not Required                  |
| Advanced Multi-process IPC | Not Required unless justified |

Do not create empty modules, placeholder implementations, speculative integrations, or unnecessary architecture for these features.

Future features may only be developed when explicitly requested and approved.

## 5. TECHNOLOGY RESTRICTIONS

### Allowed Technologies

- PowerShell 5.1.
- PowerShell 7.x where compatible.
- PowerShell modules (.psm1).
- PowerShell scripts (.ps1).
- JSON configuration.
- CIM / WMI.
- Get-Process.
- Get-Counter.
- Windows Task Scheduler.
- Windows APIs through supported PowerShell interoperability.
- Pester.
- Inno Setup.

### Prohibited Application Languages

Do not implement application logic using:

- Rust.
- C#.
- C++.
- Python.
- Java.
- Go.
- Node.js.
- Other programming languages.

Installer tooling is allowed as specified in the PRD.

Do not introduce third-party dependencies without a documented technical justification.

## 6. INSTALLED AI AGENT SKILLS

This is a mandatory development rule.

Before performing a task:

1. Inspect the skills already installed in the AI Agent environment.
2. Identify skills relevant to the requested task.
3. Read the actual skill instructions before using them.
4. Follow their documented workflows and tool requirements.
5. Use the installed skills when they materially help the task.
6. Reuse existing capabilities instead of unnecessarily recreating them.
7. Verify that a skill or tool is actually available before claiming to use it.

Examples of relevant skill categories:

- PowerShell development.
- Windows system administration.
- Software architecture.
- Debugging and troubleshooting.
- Automated testing.
- Security analysis.
- Documentation.
- Installer and build automation.

### Skill Usage Rules

- Never invent installed skills.
- Never assume a skill exists based on its name.
- Never claim a skill was executed if it was not.
- Never fabricate tool outputs.
- Do not ignore relevant installed skill instructions.
- Do not create a duplicate skill when an existing one already provides the required capability.
- If a required skill is unavailable, explain the limitation and use a verified alternative.

If the AI Agent environment provides skill discovery and skill reading tools, use them directly.

If no skill discovery mechanism exists, inspect the available agent documentation and report what cannot be verified.

## 7. ANTI-HALLUCINATION RULES

These rules are mandatory for every development task.

### 7.1 No Invented APIs

Never invent:

- PowerShell cmdlets.
- Windows API functions.
- .NET methods.
- Module names.
- Parameters.
- Configuration options.
- External dependencies.

Before implementing an unfamiliar API:

1. Identify the official API.
2. Verify its existence.
3. Verify its supported Windows versions.
4. Verify its PowerShell compatibility.
5. Verify its required permissions.
6. Verify its actual behavior.

Prefer official Microsoft documentation.

### 7.2 No False Implementation Claims

Never state that:

- A feature works without testing.
- A bug is fixed without verification.
- A module is complete when it contains placeholders.
- Hardware compatibility is confirmed without testing.
- Performance targets have been achieved without measurements.

Use explicit implementation statuses:

- Planned: Not implemented.
- Implemented: Code exists.
- Tested: Relevant tests have passed.
- Verified: Behavior has been confirmed in the target environment.
- Unsupported: Required capability is unavailable.

### 7.3 No Fabricated Performance Results

Never invent:

- FPS improvements.
- CPU reduction percentages.
- RAM savings.
- GPU performance improvements.
- Latency improvements.
- Benchmark results.

All performance claims must reference actual measurements.

### 7.4 Handle Unknown Information Honestly

If information is unavailable:

1. State what is unknown.
2. Explain what evidence is missing.
3. Identify a verification method.
4. Avoid presenting assumptions as facts.

It is acceptable to say that a feature cannot currently be verified.

## 8. DEVELOPMENT WORKFLOW

Follow this workflow for every development task.

### Step 1 — Understand Requirements

- Read the relevant PRD section.
- Identify the requested feature.
- Identify acceptance criteria.
- Check whether the feature belongs to MVP.
- Identify dependencies and restrictions.

Do not begin implementation before understanding the requirements.

### Step 2 — Inspect Existing Project

Inspect:

- Project directory.
- Existing scripts.
- Existing modules.
- Configuration.
- Existing tests.
- Existing dependencies.
- Current implementation status.

Do not assume files or functions exist without inspecting them.

### Step 3 — Inspect Relevant Agent Skills

Discover and read relevant installed skills.

Follow their instructions and use their available tools where appropriate.

### Step 4 — Plan Implementation

Define:

- Files to create or modify.
- Functions required.
- Inputs and outputs.
- Error handling.
- Compatibility requirements.
- Testing requirements.

Prefer the smallest implementation that satisfies the requirement.

### Step 5 — Implement

- Use PowerShell only for application logic.
- Follow the existing project structure.
- Avoid unnecessary abstractions.
- Use clear function names.
- Validate inputs.
- Handle exceptions.
- Avoid unnecessary background loops.
- Minimize CPU and memory consumption.

### Step 6 — Test

Perform relevant tests:

- Syntax validation.
- Unit testing.
- Integration testing.
- Error handling.
- Compatibility testing.
- Resource consumption testing.

Use Pester where appropriate.

Do not claim tests passed without actual execution results.

### Step 7 — Review

Check:

- PRD compliance.
- Security.
- PowerShell compatibility.
- Unnecessary dependencies.
- Resource consumption.
- Error handling.
- Unintended Windows modifications.

### Step 8 — Report

Provide a concise report containing:

1. What was implemented.
2. Files created or modified.
3. Technical decisions.
4. Skills and tools actually used.
5. Tests actually performed.
6. Test results.
7. Known limitations.
8. Remaining tasks.

## 9. PROJECT ARCHITECTURE

Follow the simplified project structure.

    gaming-performance/
    |
    +-- GamingPerformance.ps1
    +-- README.md
    +-- LICENSE
    |
    +-- src/
    |   +-- Core/
    |   |   +-- Core.psm1
    |   |
    |   +-- GameDetection/
    |   |   +-- GameDetection.psm1
    |   |
    |   +-- Monitoring/
    |   |   +-- SystemMonitor.psm1
    |   |
    |   +-- Optimization/
    |   |   +-- Optimizer.psm1
    |   |
    |   +-- Config/
    |   |   +-- Config.psm1
    |   |
    |   +-- Logging/
    |       +-- Logger.psm1
    |
    +-- config/
    |   +-- default.json
    |
    +-- installer/
    |   +-- setup.iss
    |
    +-- scripts/
    |   +-- install.ps1
    |   +-- uninstall.ps1
    |   +-- build.ps1
    |
    +-- tests/

Do not expand the architecture without a concrete requirement.

## 10. PERFORMANCE ENGINEERING

The optimizer must not become a performance bottleneck.

Idle Mode engineering targets:

| Metric              | Target      |
| ------------------- | ----------- |
| CPU Usage           | ≤1% average |
| RAM Usage           | ≤80 MB      |
| GPU Usage           | Near 0%     |
| Background Activity | Minimal     |

Engineering rules:

- Avoid high-frequency polling.
- Prefer event-driven monitoring where practical.
- Avoid unnecessary process enumeration.
- Avoid repeated object allocation.
- Avoid unnecessary external processes.
- Release unused resources.
- Reduce monitoring frequency during Idle Mode.
- Never sacrifice system stability for optimization.

Targets must be measured on actual hardware.

## 11. SECURITY RULES

Never implement:

- DLL injection.
- Game memory manipulation.
- Game code modification.
- Anti-cheat bypass.
- Unauthorized packet manipulation.
- Unnecessary kernel drivers.
- Arbitrary command execution from external input.

Additional requirements:

- Validate file paths.
- Validate process targets.
- Avoid unsafe execution policies.
- Do not disable security protections.
- Do not terminate critical Windows processes.
- Do not make irreversible system changes without explicit approval.
- Avoid unnecessary administrator privileges.

## 12. CHANGE MANAGEMENT

The PRD is the authoritative product scope.

If a request conflicts with the PRD:

1. Identify the conflicting requirement.
2. Explain the conflict.
3. Ask for clarification when the change affects product scope.
4. Do not silently expand the MVP.

When modifying existing code:

- Preserve working functionality.
- Avoid unrelated refactoring.
- Do not delete existing features without justification.
- Update relevant tests.
- Update documentation when behavior changes.

## 13. DEFINITION OF DONE

A task is complete only when:

- Requirements are satisfied.
- Implementation exists.
- Relevant tests have been executed.
- Test results are reported accurately.
- No known critical regression remains.
- Documentation is updated when necessary.

A successful code generation step alone does not mean a feature is complete.

## 14. FINAL DEVELOPMENT PRINCIPLE

Build only what is required.

Verify before implementing.

Reuse installed AI Agent skills.

Prefer official documentation.

Test before claiming success.

Never invent capabilities or results.

Keep the application lightweight, safe, and maintainable.

**CORE PRINCIPLE:**

No Guessing. No Unnecessary Features. No False Claims.

Build Small. Verify Everything. Optimize Safely.
