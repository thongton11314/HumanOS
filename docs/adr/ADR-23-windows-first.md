# ADR-23: Windows is the first supported OS

- **Status:** Accepted by the project owner, 2026-12-14. Still subject to G0 isolation evidence.
- **Spec context:** §03 ("one initial supported OS chosen after isolation feasibility"), §04 trusted confirmation, §16 P0, CR-04.

## Decision
Target Windows (x86_64) first for the desktop app and the isolation spikes. Keep all core crates platform-neutral, and run CI on both Windows and Linux.

## G0 work this implies
- Worker isolation spike on Windows. Candidates are AppContainer or Less-Privileged AppContainer, Job Objects (CPU/memory/process limits), restricted tokens, and the Windows Filtering Platform or AppContainer network capability removal to give the inference and parser workers no network and no arbitrary filesystem access.
- Key storage: DPAPI or Windows Credential Manager for provider tokens (broker only). Investigate TPM-backed keys through CNG.
- Trusted confirmation: a packaged Tauri window using WebView2 with no remote scripts, isolated from rendered retrieved content.

## Rule from the spec
If an independent confirmation surface or worker isolation cannot be established on Windows, disable the affected capability on Windows (§04, §16). Choosing Windows first does not waive this rule.

## Alternatives
Linux first (seccomp, Landlock and namespaces are well documented) or macOS first (App Sandbox). The owner picked Windows.

## Rollback
The core crates stay portable, so switching the first OS only affects the desktop and worker-isolation layers.
