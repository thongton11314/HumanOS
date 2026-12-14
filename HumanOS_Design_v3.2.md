# HumanOS
## Sovereign Human Continuity — Evolutionary Architecture
**Version 3.2 | 13 December 2026 | Proposed engineering baseline — conditional GO for G0/G1**

**Decision:** Build a sovereign personal intelligence control plane that can improve for decades without making any particular AI model, blockchain, software publisher, or physical embodiment irreplaceable. HumanOS is a reference application and an evolving open protocol family, not a biological replacement or a promise of immortality.

**Status:** This specification supersedes v3.1 as the documentation baseline; its engineering decisions and release boundaries remain unchanged. It retains the v3.0 MVP and resolves design-review corrections CR-01 through CR-28 through architectural controls, bounded requirements or explicit research decisions. G0 feasibility and synthetic G1 prototyping may begin; other releases require their own evidence gates. It does not establish production readiness, empirical performance, scientific proof, or market validation. Earlier specifications remain historical references, not competing normative baselines.

### Executive decisions
| Area | Decision |
|---|---|
| Philosophy | Preserve dignity, agency and authorized continuity; augmentation is voluntary. |
| First product | Personal AI control plane: useful daily work, portable context, governed actions. |
| Stable core | Small deterministic sovereignty kernel; explicit policies and trustworthy consent. |
| Evolution | Four independent loops: personal adaptation, machine intelligence inheritance, platform renewal and voluntary knowledge exchange. Evidence-gated; no self-granted authority. |
| Infrastructure | Local-first today; independently recoverable, portable hybrid and decentralized modes over time. |
| Protocol | HCP is a family of open, versioned contracts with independent conformance tests. |
| Embodiment | Future optional adapters with independent physical safety; no mind-transfer claims. |
| Commercial | Open protocol and recovery tools; paid optional convenience, compute and support. No data resale or required token. |

### Reading map
01–03 Philosophy, feasibility and product · 04–09 Architecture, authority, memory, recovery and execution · 10–12 AI evolution, protocol and infrastructure · 13–15 Security, embodiment and stewardship · 16–19 Engineering, tests, rollout and consistency · 20 Machine-readable architecture atlas.

Normative terms: MUST means required at the release to which the statement applies; SHOULD means recommended; MAY means optional. M = MVP requirement; F = later conditional capability; R = research only. All quantitative targets are proposed gates, not achieved measurements. Unspecified features are denied by default. Earlier versions are historical references; only this baseline is normative. New T23–T34 tests have explicitly assigned release gates. No future research capability is a dependency of G0/G1.

---
# 01 | Philosophy: preserving agency rather than maximizing intelligence

Human beings are more than an information store. They are embodied, social, changing, experiencing individuals. Machines can extend memory, reasoning, perception, mobility and action; they cannot be presumed to preserve the experiencing self. HumanOS exists to expand the individual's ability to choose a meaningful life, not to maximize productivity, longevity or augmentation at any cost.

The project has three objectives: preservation of authorized knowledge and identity records; augmentation of capabilities through tools; continuity of those authorized records and tools across technological generations. Its beneficiaries include people who never use a robot, neural interface or AI model. A user may remain entirely biological, operate locally, refuse a model upgrade, or leave the ecosystem.

### Constitution (C01–C10)
| ID | Principle | Enforceable project commitment |
|---|---|---|
| C01 | Dignity | No scoring of human worth; no compulsory augmentation or exploitative dependency. |
| C02 | Identity | Distinguish subject, device, agent and representation; no silent impersonation. |
| C03 | Memory | Inspect, correct, export, restrict and delete governed records; explain limits. |
| C04 | Freedom | Independent exit, documented formats, replaceable providers and manual operation. |
| C05 | Voluntary evolution | Informed opt-in; no silent expansion of scope; safe withdrawal where feasible. |
| C06 | Privacy | Minimum necessary data; separate disclosure authority; no sale of personal data. |
| C07 | Continuity | Recover and migrate authorized information; never equate a copy with survival. |
| C08 | Self-determination | Deterministic bounded delegation, explicit approval, revocation and oversight. |
| C09 | Disconnect | Stop machine processing, revoke integrations and leave without permission. |
| C10 | Equality | Equal dignity regardless of wealth, ability, biology or augmentation; accessibility. |

These principles are project commitments, not assertions of new legal rights. Safety, legitimate legal obligations and others' rights bound all operations. Within these constraints, current explicit user decisions take precedence over old delegations and inferred preferences. No model may grant consent, amend constitutional principles or override safety. A constitutional amendment requires human-led public review, versioned rationale, compatibility assessment and affirmative adoption where existing rights or permissions would change. Users may retain compatible safe versions or export; known-dangerous versions may lose external execution support, never access to their own recoverable data.

When individual privacy conflicts with civilization-wide preservation, private records remain private by default. A separately consented cultural or scientific archive may accept contributions under clear terms. Legal exceptions require actual authority, narrow scope, review and documentation. HumanOS does not adjudicate contested legal rights autonomously.

---
# 02 | Theory, scientific feasibility and evidence

The roadmap is a portfolio of independent achievements, not a prediction that humanity will inevitably become machine-based. Each achievement must deliver value even if subsequent research fails.

| Horizon | Claim and artifact | Evidence gate |
|---|---|---|
| H0: biological choice | Useful manual access without augmentation | Accessible, offline and exit usability tests |
| H1: informational continuity | Portable encrypted memory and identity records | Independent restore and semantic round-trip tests |
| H2: cognitive augmentation | Better task outcomes with human-governed AI | Controlled comparisons with existing tools; measured errors |
| H3: multi-embodiment | One person interacts through multiple interfaces | Simulation, then device-specific safety validation |
| H4: neural integration | Authorized assistive interface to nervous system | Independent ethics, clinical and regulatory gates |
| H5: functional representation | Labeled simulation of selected human attributes | Provenance, accuracy, consent and impersonation tests |
| H6: phenomenal continuity | Hypothesis of subjective experience across substrates | Unresolved science; no current acceptance test or product commitment |

Distinguish informational, functional, psychological, legal and phenomenal continuity. Only informational continuity is a core engineering guarantee within a bounded threat model. Psychological similarity is approximate and test-dependent. Legal continuity is decided by competent authorities. Phenomenal continuity is not established by memory, behavior, cryptographic identity or a machine's self-report. A digital copy may diverge immediately; the biological original is never deemed disposable. No experiment in this roadmap authorizes destructive mind uploading, invasive self-experimentation or ending a person's life on the premise that a replica preserves them.

The conceptual foundations include humanism, cognitive liberty, the extended mind, transhumanism understood as voluntary augmentation, and personal identity theory. The system remains neutral among competing theories of consciousness. Potential future artificial moral status requires independent scientific and ethical review; current software is treated as a tool, not automatically a person. A credible change in that evidence triggers a constitutional review, not an automated personhood decision.

### Purpose, capability and meaningful choice (CR-17, CR-18, CR-27)
HumanOS must not optimize humanity toward a single ideal. Separate enduring constitutional constraints, the individual's revisable goals, task-local objectives and replaceable optimization algorithms. A task objective records the user's stated outcome, constraints, success evidence, expiry and permitted assistance mode. It cannot become a global life objective. When goals conflict, present alternatives and ask for a choice; do not infer permission from predicted satisfaction, productivity or historical behavior. Engagement, persuasion, dependence and time spent with AI are not success objectives. Do not exploit a person's vulnerabilities to retain their attention or sell services.

| Assistance mode | Contract |
|---|---|
| Teach | Explain concepts and provide practice; let the user attempt the task. |
| Assist | Collaborate, expose evidence and let the user choose. Default for advice. |
| Automate | Execute only a separately granted, bounded operation; no implicit escalation from Assist. |
| Challenge | With opt-in, surface competing hypotheses and uncertainty respectfully; no manipulation or coercion. |
| Independent | Disable AI for the selected task; preserve manual reading, search, export and settings. |

MVP exposes Assist and Independent; existing exact-approval automation remains M07. Teach and Challenge are future usability experiments, not required new agents. Evaluate capability preservation only for user-chosen skills: compare unaided and assisted task performance over time, and ask whether assistance improves the person's own goals. Do not penalize reliance on assistive technology or assign a human capability score. A person may choose convenience, rest or assistance instead of training. Continuity is optional, time-limited where requested, and never conditioned on accepting indefinite digital existence. The project makes no claim that immortality is desirable or possible. Any research on long-duration representations must include consent renewal, withdrawal, deletion limits, disputed succession, psychological welfare and separate moral-status review if evidence warrants it.

### Evidence discipline
Every future proposal MUST record its theory, assumptions, measurable prediction, falsification criterion, risks, reversible experiment and stopping condition. Distinguish normative decisions, engineering hypotheses, empirical results and unresolved scientific claims. An experiment that fails is recorded; the agent may not erase negative results to improve its evaluation. No simulated or benchmark outcome is promoted to a real-world claim without independent evidence.

---
# 03 | Product: personal AI control plane

The entry point is a private command center for adults who use more than one AI service and repeatedly need to recover information, prepare for meetings and coordinate personal work. Privacy is an enabling property, not the only selling proposition. The test is whether users accomplish useful tasks with less repeated context entry, clear authority and genuine portability.

| ID | MVP functional requirement | Observable result |
|---|---|---|
| M01 | Local identity, encrypted vault, lock and recovery | Unlock only with valid credentials; recover from clean install. |
| M02 | File import, provenance, local search, correction | Source-grounded answers; deleted records absent from active search. |
| M03 | Read-only Gmail and Calendar on demand | Scoped access visible; disconnect stops new reads. |
| M04 | Daily briefing and meeting preparation | Cited sources, freshness, uncertainty and missing-data labels. |
| M05 | One isolated local model and one opt-in cloud adapter | Switch without reimporting memory or widening disclosure. |
| M06 | Kernel-mediated reads, disclosures and actions | No worker has ambient credentials or direct connector access. |
| M07 | Local email draft and approved calendar creation | No email sending, attendees, payments or broad autonomous writes. |
| M08 | Authority dashboard and receipts | Exact destination, payload, decision, effect and known outcome. |
| M09 | Pause, revoke, disconnect and budget limits | No newly authorized dispatch after local revocation commits. |
| M10 | Encrypted open export and verified clean-device restore | No publisher account or chain needed to recover. |
| M11 | Delete, retention and derived-data invalidation | Active copies and dependencies removed; external limits visible. |
| M12 | Versioned agent/model evaluation and manual upgrade | Known regression blocks promotion; no automatic permission expansion. |
| M13 | Recovery quarantine and independent export reader | Restored data is accessible without restoring execution grants. |

MVP constraints: one adult, one operational desktop at a time by convention (not global enforcement); one initial supported OS chosen after isolation feasibility; Windows/macOS portability targeted after test coverage. English-first, personal accounts, manually initiated tasks. Offline use includes vault/search and installed isolated local inference. Background execution while locked, asleep or absent is not promised. No open marketplace, arbitrary MCP tools, unsandboxed code execution, external email sending, finance or medical actions, legal advice automation, shared employer data, automatic inheritance, multi-writer synchronization, robots or neural capture. ICP is an optional gated pilot, not a dependency.

### Experience design
Today shows actionable briefings, task status and source freshness. Ask shows model, source selection, exact remote disclosure preview and local-only mode. Vault shows provenance, correction, deletion and export. Authority shows grants, scopes, destinations, budgets, expiry and revocation. Approvals renders canonical action content on a trusted confirmation surface. Activity distinguishes authorized, sent, completed, unknown and verified. Evolution shows version, changes, eval outcomes, personal learning proposals and rollback/disable controls. Recovery shows last tested backup, known copies and quarantine status.

Onboarding: create local vault and recovery kit; explain permanent-loss risk; test restoration before connectors; choose local-only by default; import one document; opt into individual provider scopes; complete one useful task; review receipt. Manual viewing and export remain available when models are disabled. Keyboard accessibility, readable confirmations and clear status are release criteria.

### First value and comparative proof (CR-28)
The initial product is a portable personal AI workspace for recurring document recall and meeting preparation. The minimum demonstration is not another chatbot: import synthetic knowledge once, answer with citations using two independently configured models, restore through a clean environment without publisher login, recover policy templates without reactivating grants, and reject an unauthorized simulated action. Demonstrate this with the original application and a separately implemented archive reader with no runtime dependency on the application; independent human verification follows before G3. A separately developed full HCP implementation is a later F05/G4 test, not falsely implied by the first reader. Actual user value requires a separate comparison with existing workflows; architectural portability alone does not prove demand.

---
# 04 | Architecture: stable authority, replaceable implementations

The architecture separates four planes and an optional trust network. The AI is an untrusted planner. The kernel, not the AI, is the authority. The update mechanism is outside the agent's control. The boundary is enforced by operating-system isolation, typed interfaces and deterministic validation, not prompt instructions alone.

```text
 HUMAN + TRUSTED CONFIRMATION + MANUAL RECOVERY
                       |
                AUTHORITY PLANE
       Identity / policy / consent / grant / permit
                       |
             reference monitor (kernel)
                /       |        \
          DATA PLANE  EXECUTION   EGRESS GUARD
          vault       PLANE       model disclosure
          memory      broker      provider router
          index       receipts         |
                \       |        /     |
                 typed requests   approved adapters
                       ^
              INTELLIGENCE PLANE
       isolated planner, model, agents, evaluators
               no ambient authority

 EVOLUTION CONTROL PLANE (separate release authority)
  proposals -> test sandbox -> human review -> signed artifact

 OPTIONAL TRUST NETWORK: encrypted replication / checkpoints /
 cooperating authority coordinator, each separately opt-in
```

The trusted computing base (TCB) includes the OS, native core, secure key storage, trusted confirmation UI, reviewed broker/egress adapters and update verification. A compromised privileged OS, trusted core or authorized publisher can violate guarantees; HumanOS cannot solve this by declaring itself sovereign. Reduce the TCB, expose its versions and test isolation. On an untrusted device, refuse sensitive processing rather than promise confidentiality.

### Module boundaries (one repository initially)
| Module | Contract and authority |
|---|---|
| HCP Identity | Subject/device/agent/representation IDs, key lineage and recovery records. |
| HCP Memory | Versioned records, claims, dependencies, correction, export/import. |
| Sovereignty Kernel | Policy evaluation, grants, approvals, permit consumption, pause. |
| Intelligence Runtime | Bounded proposals, retrieval requests, inference, task results. |
| Execution Broker | Reviewed adapters, durable intents, reconciliation, receipts. |
| Evolution Controller | Versioned candidate artifacts, evaluation, release verification. |
| HCP Embodiment (future) | Portable session/command semantics; no direct motor authority. |
| Reference application | Desktop UI and manual access; not the definition of HCP. |

Implement as modular Rust crates with a separately isolated agent/model worker; use a process boundary for risky parsers. Trusted confirmation MUST be a packaged local surface, isolated from retrieved HTML and untrusted rendering, invoking the same canonical payload digest checked by the kernel. No remote scripts in a privileged webview. If an independent confirmation surface cannot be secured on a platform, disable external writes on that platform. A compromised trusted confirmation or host remains a residual risk.

---
# 05 | Identity, authority and cryptography

Separate stable identity from keys and from the legal person. A random subject ID identifies an HCP subject, not verified legal status. Key histories authenticate records; they do not prove consciousness or legal identity.

| Entity | Lifecycle |
|---|---|
| Subject ID | Stable random identifier; exportable; explicitly scoped mappings to provider accounts. |
| Root signing key | Offline/recovery-protected long-term signing authority; used for device enrollment and rotation, not everyday receipts. |
| Device key | Unique generated key for an enrolled instance; session-level access and signing. |
| Agent ID | Unique runtime/workflow instance with scoped, expiring grants; no root key. |
| Representation ID | Distinct derivative identity and source lineage; never inherits identity or authority. |
| Authority epoch | Versioned enrollment/recovery generation within an authority domain; not globally ordered offline. |
| Policy revision | Monotonic within that epoch; increment on revocation, pause or policy change. |

Proposed cryptographic suite for feasibility testing: random 256-bit vault root key; passphrase-derived Argon2id KEK with calibrated memory/time and salt; separate high-entropy recovery secret and recovery KEK; HKDF-SHA-256 versioned domain labels; per-object random DEKs; XChaCha20-Poly1305 authenticated object encryption; SQLCipher for structured storage; Ed25519 signatures; authenticated metadata binds object ID, vault, schema and algorithm suite. Use established reviewed libraries, never custom primitives. Root signing key is separately wrapped and normally locked; device keys sign routine receipts. Provider tokens live in OS credential storage accessible only to broker, not export or agent. No plaintext temp files, WAL, crash dumps, logs, or memory claims beyond verified host capabilities.

Key records include suite ID, purpose, public key, issuer, validity, version, predecessor, revocation status and signed transition. Algorithm allowlists reject unknown or deprecated suites for new writes. Migration generates new keys, authenticates old data, re-encrypts, verifies round-trip, then switches atomically; legacy read support is isolated and time-bounded according to risk. Never roll back to a compromised key or suite just because an old client supports it. Post-quantum algorithms are a research/migration concern; select standardized audited libraries only after feasibility and interoperability review.

### Enrollment and restore
Clean enrollment creates a root and device record. Restore never reactivates a device or agent ID, provider tokens, executable approvals or live jobs. It creates a new device and marks authority QUARANTINED. Root-key use for enrollment requires independent recovery authentication; root recovery may create a fork. Old device revocation is not automatic, and a compromised root key may create competing histories. Display fork warnings and provenance, rotate credentials at external providers and reconcile unresolved operations before writes resume. A user may recover a read-only archive offline even when external coordination is unavailable.

---
# 06 | Memory, evolving identity and information flow

Personal memory is an evidence-bearing record system, not an unconstrained model-generated personality. The system maintains a temporal model of recorded facts and preferences; it does not claim to model all aspects of a person.

| Object | Required semantics |
|---|---|
| Source | Origin, account reference, acquisition time, provenance, permission and retention. |
| Record | Stable ID, version, content reference, hash, owner/context, sensitivity, deletion state. |
| Claim | Statement, supporting source IDs, asserted/observed/inferred status, confidence, valid time, recording time. |
| Preference | Explicit or inferred status, scope, last confirmation, expiration and history. |
| Derivation | Source dependencies, model/version, transformation, classification and freshness. |
| Representation | Separate ID, source lineage, authorized uses, expiry and visible synthetic label. |
| Tombstone | Minimal scoped deletion/suppression marker; no plaintext deleted content. |

Use transactional SQLite + SQLCipher, encrypted object storage and FTS5. Optional local embeddings are rebuildable derivatives, not authoritative data. Sandbox text/PDF parsing; reject active content and cap resources. Imported records, emails and model text never become commands. User-confirmed preferences may steer suggestions but cannot change security policy or confer consent. Inferred facts remain hypotheses until confirmed; provenance and conflicts are visible. Record historical changes without freezing the user into an obsolete persona. Do not silently infer diagnoses, identity attributes or psychological traits from sparse records.

### Identity over time (CR-25)
The five identity views are projections of the same authorized evidence, not five legal persons or an authoritative personality score.

| View | Required interpretation |
|---|---|
| Historical | Past dated statements; not presumed current. |
| Present | Latest explicit, scoped statement from the person; current decisions govern. |
| Inferred | Machine-generated hypothesis with evidence and uncertainty; never consent. |
| Aspirational | User-defined goals and desired capabilities; may be revised or withdrawn. |
| Represented | Labeled derivative with separate ID, authorized source versions, scope and expiry. |

Store valid time, recorded time, source, supersession and explicit/inferred status for claims. If two current explicit statements conflict, ask rather than select based on recency alone. Current authenticated instructions govern new tasks within safety and legal constraints; grants and approvals still require the trusted authority workflow. A representation cannot assert a new preference on the person's behalf. Correction or withdrawal invalidates governed derived indexes and representations; separately exported copies may remain outside control. Test with contradictory dated beliefs, stale retrieval and revoked representation permissions.

### Classification and disclosure
Use D0 public, D1 personal, D2 sensitive and D3 secret (distinct from constitutional C identifiers). Unknown = D2. D0/D1 require destination- and purpose-scoped cloud permission; MVP D2 stays local and is forbidden in cloud inference or external calendar payloads. D3 never enters model context. Derived records inherit maximum source restriction plus context-level sensitivity. Explicit trusted reclassification needs recorded rationale; prohibited secret and third-party restrictions cannot be waived merely by relabeling. Combining individually benign records may expose sensitive inferences; evaluate the full outbound context and destination, minimize excerpts, preview actual data, deny uncertainty by default. No guarantee of perfect detection or remote deletion.

Correction/deletion walks a dependency graph: remove active object, chunks, embeddings, summaries, cached prompts and derived claims; recompute allowed derivatives; invalidate stale queued requests. Suppress reimport by scoped stable external reference where possible. Tombstones are themselves sensitive, encrypted and retained only as necessary. Old offline backups and external recipients cannot be reliably erased. If deletion markers are unavailable after restoring an older archive, the user MUST see a rollback warning and review recovered content before reconnection or reindexing for AI. Do not falsely promise global erasure or rollback resistance offline.

---
# 07 | Deterministic governance and execution permits

Authorization is deny-by-default and independently evaluated for reads, inference disclosures, credential use and writes. The kernel validates trusted task envelopes; model-generated labels are not proof of purpose. A connector scope is an upper bound, not a HumanOS grant. Each grant has actor, capability, resource selectors, destination, purpose, validity, budgets and explicit risk limits. No ambient authority; no recursive subdelegation in MVP.

| Operation | MVP rule |
|---|---|
| vault.read/search | Scoped user/task grant; locked vault denies. |
| gmail.read / calendar.read | Authorized account, filters, item and time limits; no raw tokens to model. |
| model.infer.local | Approved isolated model and allowed context. |
| model.infer.remote | Separate provider/content/purpose grant; D2/D3 denied; novel context reviewed. |
| email.draft.local | Local only; no external send operation exists. |
| calendar.create | Exact action approval; D0/D1 only; no attendees; selected calendar. |
| backup/export/delete | Direct authenticated human control; no agent-driven export or delete. |
| policy/key/update change | Trusted manual workflow; no model or ordinary agent capability. |

Evaluate in order: platform safety hard-deny; valid unlocked session and device state; actor identity and task binding; pause/revocation; data/disclosure restrictions; capability/resource/destination matching; expiry and budget; required approval; permit consumption. Deny on missing values, unknown schema, stale version, ambiguity, unsupported operation or inability to persist intent. Hard constraints cannot be overridden by user grant. Use transactional compare-and-set on policy revision and permit consumption; do not expose reusable bearer credentials to agents.

An action envelope includes subject, device, authority epoch, session, task, agent, capability, exact typed payload, account, destination, resource IDs, classification, policy revision, connector schema version, nonce and deadline. Canonical encoding (e.g., RFC 8785 JSON restricted to tested field types) produces a SHA-256 digest with version/domain separation. Trusted confirmation displays that exact operation including data, account and effect. Any material edit invalidates approval. Approval expires within five minutes or task deadline, single-use and session-bound. The broker verifies just before issuing the external call; revocation and dispatch are serialized within the local authority domain. Revocation prevents new local dispatch authorizations, not an already dispatched or remote-accepted effect. A recovery read or queued job never constitutes consent.

Default task budget proposal: 20 tool proposals, 50 retrieved items, five minutes; configurable within hard limits. Limit tokens, bytes, retries, connector calls and cost. Pause increments revision, suspends grants and invalidates approvals; resume requires human confirmation. Revocation disables the selected grant. Do not allow a model to automatically renew expired grants.

---
# 08 | Durable execution and audit

The broker handles external side effects as distributed operations, not exactly-once transactions. Each job has idempotency identity, canonical digest, decision, intent, dispatch marker, external reference and outcome. Persist intent before any call; require permit consumption and durable status transition in one local transaction. A crash after intent but before provable dispatch is conservatively treated as uncertain unless the transport guarantees no send. Do not re-execute on restart without reconciliation.

```text
PROPOSED -> AWAITING_APPROVAL -> AUTHORIZED -> DISPATCHING
    |             |                  |            |
 DENIED        REJECTED           EXPIRED         +-> SUCCEEDED
 CANCELLED     EXPIRED            CANCELLED       +-> FAILED (known)
                                                +-> UNKNOWN
                                                     |
                                               RECONCILIATION
                                             -> confirmed result
```

Calendar writes use a provider-supported client-generated identifier or verified equivalent; validate destination, start/end, timezone and content. A timeout after dispatch is UNKNOWN. Reconcile by ID or human inspection; retry a write only with proof of non-execution or tested idempotency and still-valid fresh authorization. If API cannot support safe reconciliation, disable that write integration. Read retries are bounded with backoff. UNKNOWN records cannot disappear merely because normal receipts expire: retain the minimal encrypted reconciliation record until resolved or explicitly accepted as unresolved by the user. Preserve non-executable unresolved records in backup; never restore a pending action as executable.

Receipts record actor, capability, policy revision, timestamp, action digest, outcome, prior hash and device signature, with minimal resource references. Avoid plaintext prompts, secrets or unnecessary metadata. Encrypted local receipt chain provides tamper evidence, not completeness or factual truth. An external checkpoint authenticates a committed prefix if independently verified; omitted actions and false receipts remain possible. Retention compaction creates a new epoch with an optional linking digest; show verification gaps. Default detailed receipts 90 days, configurable; caches seven days; task context discarded unless explicitly saved. On audit persistence failure, block external calls and disclosures; permit manual read-only recovery. Do not record deletion identifiers in public immutable logs.

---
# 09 | Recovery, portable sovereignty and device conflicts

Sovereignty is a set of measurable bounded properties, not a binary label. HumanOS MUST deliver provider-independent local unlock, export, read and restore without publisher consent. It MUST disclose dependency on endpoint integrity, keys, chosen providers, backup durability and network availability. It cannot guarantee restoration after every copy and key is lost, or instant revocation on disconnected devices.

MVP backup: encrypted consistent snapshot with authenticated inventory, format version, records, policies, device/key lineage, deletion markers, receipt evidence and unresolved reconciliation records. Exclude OAuth tokens, API keys, sessions, permits, executable jobs and plaintext temp files. Separate recovery-derived backup keys from vault encryption. Verify manifests, integrity, compatibility and required space; restore atomically into quarantine. Offer read-only independent export reader. Recommend at least two independent encrypted copies plus offline recovery secret and periodic clean-device test. Default target RPO = last verified backup, not guaranteed daily; proposed target RTO under 30 minutes for 1 GiB on defined reference hardware excluding download and reconnect.

Later replication (F01): client-encrypted chunks plus authenticated manifests to independently chosen storage endpoints; verify periodic retrieval and restore, not just upload success. Offer optional threshold recovery (e.g., 2-of-3 independently chosen custodians with vetted implementation) only after threat model, collusion, loss and rotation tests. Never make custodians or a vendor mandatory. No replication of plaintext or credentials. Do not claim threshold recovery prevents all collusion or catastrophic loss.

Later coordinated authority (F02): use an online authority coordinator or quorum, separate from content storage, to issue short-lived device execution leases with monotonic fencing tokens. Cooperating broker MUST verify current epoch/lease at dispatch; stale devices lose new coordinated writes. Lease expiry bounds offline delegated execution only where verified clocks and enforced gateways exist. Third-party APIs generally do not understand fencing tokens; an old device holding its own OAuth tokens can bypass this coordinator. For strong shared-account execution, use a single cooperating credential gateway with exclusive provider credentials and revoke independent tokens; evaluate privacy and availability tradeoff. Otherwise explicitly label best-effort device coordination. Network partition yields offline local reads, no new coordinated side effects. Never silently merge conflicting authority state.

Memory synchronization (F03) is distinct from authority: immutable record versions with causality metadata and explicit conflicts; merge non-conflicting records or use proven CRDT only for appropriate fields. Deletion markers and divergent claims require review; no last-writer-wins for consent, device enrollment, keys or grants. Conflict resolution creates a new explicit signed authority epoch through a verified recovery path; offline roots can still fork, so relying parties must select and validate a lineage rather than assume global consensus.

---
# 10 | Evolution engine: learning without surrendering authority

HumanOS must improve when better models, tools, scientific knowledge and user needs emerge. Evolution is a governed property of the architecture, not unrestricted self-modification. Four independently versioned artifacts evolve: personal memory, task/workflow skill and evidence, model/adapter configuration, and platform/protocol code. Collective contributions are separately consented inputs to the skill/evidence loop, not a fifth source of authority. Authorization and constitutional changes use separate human-controlled processes. No learned preference, eval score, agent message, model update or downloaded skill grants authority.

### Four loops at different timescales
| Loop | Inputs | Candidate | Promotion authority |
|---|---|---|---|
| Personal adaptation (per task) | Explicit correction, feedback, authorized records | Versioned preference/claim or suggested workflow | User or preapproved narrow non-security retention rule |
| Intelligence improvement (periodic or on demand) | Redacted task metrics, synthetic tests, approved examples, new models | Prompt, model routing, skill, adapter configuration | Human-reviewed evaluation and signed artifact; explicit user acceptance for material changes |
| Infrastructure evolution (release cycle) | Security reports, standards, research, migration tests | Code, schema, crypto, protocol version | Independent maintainers and release process; local verifier and user controls |
| Collective learning (future, voluntary) | Explicitly contributed public/licensed artifacts and shared research | Quarantined knowledge or skill package | Independent community review and recipient-side validation; no shared private memory or imported grants |

Personal learning is retrieval-based initially; it updates an inspectable memory store rather than fine-tuning on everything a user says. Corrections supersede prior claims, including their derivative indexes. No default training on personal records, no cross-user memory, no global learning from private feedback. Later local fine-tuning requires separate consent, isolated data, deletion/retraining limitations and a reversible evaluation plan. Global improvements use synthetic, licensed, public or specifically consented and minimized data; opt-out must not degrade access to owned records.

### Evolution state machine (E01–E08)
| ID | Stage | Required output and invariant |
|---|---|---|
| E01 | Observe | Authorized telemetry or user feedback; local by default; source and consent recorded. |
| E02 | Hypothesize | Proposal with measurable expected benefit, baseline, threat impact, test and stop rule. |
| E03 | Build | Versioned candidate in isolated workspace; dependency pins and artifact digest; no live secrets. |
| E04 | Evaluate | Frozen holdout, adversarial tests, deterministic security invariants, cost/latency and compatibility. |
| E05 | Review | Human approves or rejects with evidence and residual risk; conflicts disclosed; no self-approval. |
| E06 | Shadow / stage | Replay or shadow on approved data with no side effects; limited canary only after gates. |
| E07 | Promote | Signed artifact verified by client; capabilities diff reviewed; fresh grants where needed. |
| E08 | Monitor / revert | Local health checks, user disable, failure triggers, compatible rollback or forward recovery. |

Rejected candidates remain in a versioned non-sensitive evidence log. Any model-generated code is untrusted source material; build only in an isolated development environment, never load it as privileged code into a running personal instance. Candidate workers lack production credentials, release signing keys and access to the authority plane except typed test interfaces. An AI may propose tests, but the trusted release process owns the test oracle and holdout. An agent cannot change its own evaluation thresholds, edit its production artifact, approve its release, widen data access or remove the kill switch.

### Evaluation contract
Each candidate manifest records artifact ID, parent, kind, digest, dependencies, protocol version, required capabilities, supported schemas, data provenance, threat changes, evaluation suite/version, baseline and measured outcome, resource ceiling, migration and rollback/disable strategy, review attestations and signature. A signature authenticates a publisher, not correctness. Model identity must be pinned where possible; mutable hosted model IDs are tagged as such and continuously evaluated, not treated as identical behavior. If a provider silently changes behavior, disable risky workflows or require revalidation.

Hard gates are conjunctive, not a weighted score: no known invariant violation in the test suite; no unapproved privilege or egress increase; no unresolved critical security issue; migration/restore and failure-injection pass; no unsupported schema; cost and latency inside approved envelope; human release authorization. An unknown gate fails closed. These gates reduce risk but cannot prove all behavior safe. Compare candidate against baseline on representative tasks, including ordinary, adversarial, ambiguous, long-context and stale-source cases. Keep a disjoint holdout, rotate it under reviewer control, and report confidence intervals and limitations when sample sizes permit. An aggregate quality gain cannot compensate for a safety failure or conceal a severe regression for a subgroup or task family.

Proposed initial product-quality gates: at least 100 representative synthetic/consented tasks, no known unauthorized dispatch in the deterministic/adversarial suite, noninferiority on source-grounded correctness and task success (predeclare margins), no newly introduced high-severity privacy failure, within user-approved spend, and manual review of failures. These are engineering starting thresholds, not guarantees or results. More consequential capabilities require larger evidence and independent review. Never equate passing 100 cases with a 100% guarantee.

### Update safety and adaptability
Use versioned model adapters behind describe/infer/cancel/usage contracts, typed tool schemas and capability negotiation. Route local vs cloud only by explicit user policy; optimize quality, cost and latency within the permitted set, not by silently changing provider. If no compliant model exists, return a useful error or manual workflow. Exclude D3 secrets and respect source/destination restrictions even for evaluations. Local workers MUST have no arbitrary network or filesystem access; an unisolated loopback server is not approved private inference.

A signed update includes change summary, permissions diff, migration plan and compatibility range. Verify trusted signing keys and release metadata; protect against rollback to known vulnerable releases and mix-and-match artifacts. Before schema migration make a verified encrypted backup and test forward/restore compatibility. An application rollback never rolls back policy revisions, deletion markers, key revocations or reconciled external effects. If the old binary cannot interpret the current authority/data schema safely, disable execution and use an independent reader or forward fix. A disabled plugin or model cannot keep background jobs running. No remote configuration may silently introduce new execution authority.

### Metacognition and calibrated abstention (CR-19)
MVP answers must distinguish directly supported claims, inference, disagreement, missing evidence and stale sources. Each model adapter returns source references, version, task status and uncertainty indicators; self-reported numerical confidence is not proof of calibration. Use deterministic checks for missing citations, inconsistent dates, unavailable tools and source freshness where feasible. For factual tasks evaluate claim support and selective accuracy on labeled examples; calibrate any probabilistic confidence on independent data, and report coverage as well as error to prevent passing by refusing everything. Unfamiliar or contradictory tasks with consequential effects must produce a clarification, safe manual alternative or escalation instead of a fabricated result. Model disagreement is a signal for review, not a voting mechanism establishing truth. Unknown failure modes remain possible.

### Machine Intelligence Inheritance (CR-21)
Make improvement cumulative at the artifact level, not dependent on preserving a model's weights or hidden reasoning. Add a versioned evidence catalog that stores portable, inspectable skill definitions, reproducible experiment records, source-grounded knowledge, evaluation fixtures, known failures and decisions. Begin with a repository-local catalog of synthetic fixtures and verified workflows; personal records stay in the encrypted vault. This is part of the engineering process, not a new public service.

| Artifact field | Required meaning |
|---|---|
| identity and lineage | Artifact ID, version, digest, parent, author/source and creation time. |
| task contract | Inputs, outputs, declared capability needs, preconditions, limitations and supported schema versions. |
| evidence | Reproducible procedure, fixtures, observed outcomes, baseline, uncertainty and known negative results. |
| rights and sensitivity | Source license, consent and classification; dependency and deletion references. |
| validity | Environment, dependencies, expiry/revalidation trigger, status and retirement reason. |
| review | Independent evaluator, test suite/version, review record and signature where applicable. |

Lifecycle: proposed -> quarantined -> tested -> reviewed -> eligible -> active -> stale/retired/revoked. A candidate can be refuted or returned to quarantine from any stage. Promotion remains E01–E08; eligible does not mean authorized to execute. No imported artifact carries credentials, grants, executable jobs or instructions with higher authority than the kernel. Validate dependencies and licenses, bind evidence to the exact artifact digest, and re-evaluate on a new model/environment. Preserve non-sensitive negative evidence without retaining deleted personal content. Personal-derived skills inherit source restrictions and are invalidated when sources are withdrawn. Do not store hidden chain-of-thought; store reproducible methods, conclusions and evidence. Cross-model inheritance is measured by repeatable task performance, not by assumed transfer of intelligence.

### Independent verification and constitutional regression (CR-17, CR-23)
The proposer/implementer may not control the trusted test oracle, release keys or the final review. Separate evaluation fixtures, artifact approval and signing from candidate workspaces. Use a separately controlled holdout, deterministic authorization/property tests, negative cases, adversarial review and failure injection; consider model checking for the small permit/revocation state machine. Multi-model review can generate hypotheses but does not replace deterministic checks or independent human review. For G0/G1 a solo maintainer may develop with AI and record reproducible evidence, but must label review as non-independent; public beta remains blocked until qualified independent review is available.

Add behavioral regression cases for manipulation, coercion, unnecessary disclosure, dependency-inducing defaults, forced augmentation and pressure to accept an upgrade. Compare task success, user understanding and chosen assistance mode against a baseline, with subgroup and task-family reporting when sample sizes permit. A test suite cannot establish absence of manipulation; provide a user reporting route, disable/withdraw capability, and investigate credible reports. A critical invariant failure blocks promotion regardless of aggregate quality or revenue. Security-critical thresholds and fixtures may change only through separately reviewed, versioned governance; do not let a candidate alter the test harness that judges it.

### Evolution through simplification (CR-24)
Treat removal, consolidation and replacement as first-class candidates. Prefer the least complex compliant mechanism that meets predeclared task quality, latency, accessibility, privacy and cost constraints. Track maintenance burden, dependencies, resource consumption and duplicated capabilities in the proposal. A retirement plan identifies affected data, jobs, adapters, users, migration and rollback limits; stop new jobs, reconcile uncertain effects, export governed data, remove obsolete grants and test the independent reader. A model downgrade or component removal must never restore old permissions, deleted data or revoked keys. When safe rollback is impossible, disable the capability and forward-migrate. Do not retain an obsolete component only to preserve an architecture diagram.

### Practical example: better meeting preparation
The user corrects the AI's interpretation of a recurring meeting. HumanOS records an explicit, scoped preference with source and expiry; it changes the next briefing but cannot authorize reading more email. Separately the evolution engine observes a new model adapter, tests it using synthetic calendar/email fixtures, compares factual grounding, injection resistance and cost, and proposes a signed candidate. The user can enable it without reimporting memory. If the new model invents action receipts or asks for prohibited egress, the kernel blocks calls and the runtime can be disabled. Old data and authority remain intact.

---
# 11 | Human Continuity Protocol (HCP): long-lived interoperability

HCP is a proposed open protocol family; HumanOS is its first reference implementation. The smallest useful protocol is an encrypted portable archive and independent reader. Do not attempt to standardize consciousness, every domain or all agent frameworks before proving that two independent implementations exchange information correctly.

| Contract | Required scope and maturation |
|---|---|
| HCP-01 Archive | Versioned manifest, object inventory, encryption suites, integrity, schema discovery, export/import. MVP subset. |
| HCP-02 Identity | Subject/device/agent/representation identifiers, key transitions and signed lineage. MVP subset. |
| HCP-03 Memory | Source, record, claim, preference, derivation, provenance and deletion metadata. MVP subset. |
| HCP-04 Authority | Portable policy templates and constraints; never portable live credentials or approval tokens. MVP subset. |
| HCP-05 Transport | Capability negotiation, sync conflicts, authenticated replication, optional coordinated authority. Future. |
| HCP-06 Embodiment | Session identity, capability and command schema with separate physical safety. Research. |

Illustrative archive envelope (not a finalized wire format):
```text
manifest: format_major, format_minor, archive_id, suite_id
          subject_id, schema_set, encrypted_object_inventory
          key_lineage, creation_context, feature_flags
          authenticated_integrity, required_reader_capabilities
payload:  records, claims, preferences, policy_templates
          deletion_markers, non_executable_reconciliation
          optional_receipts, optional_anchor_proofs
```
Sensitive manifest fields, including subject ID, belong inside authenticated ciphertext wherever feasible; clear header holds only necessary format/KDF data. Bound sizes, nesting and decompression; validate schema before materializing. A signed archive does not imply every claim is true. Use versioned canonical encoding, field definitions, golden test vectors, negative cases, semantic round trips and reproducible public test fixtures with no personal content.

Major versions may require migration; compatible minor versions preserve unknown optional fields when safe. Unknown required fields, unsupported suites or incompatible authority schemas deny execution; users may export/read safely supported subsets with explicit warning. A receiving system cannot be compelled by exported metadata to honor consent or delete decrypted copies; recipient disclosure is a distinct authorization decision. Import creates fresh local grants only after explicit review; policy templates are recommendations and constraints, never activated credentials. Derivative representations receive new IDs, clear labeling, provenance, scope and expiry; they cannot inherit legal identity or authority.

Long-term archival tests: restore without original vendor, independently read documented archives, migrate across two schema versions and two implementations, rotate crypto suites, export before shutdown, preserve signed evidence where feasible. Periodic archival media refresh and migration are necessary; no permanent storage guarantee. Publish specification under permissive terms, conformance suite, reference reader and version governance. Prefer existing open standards where suitable rather than inventing unnecessary identity or transport protocols; evaluate current standards in P0.

---
# 12 | Infrastructure and the purpose of decentralization

Decentralization is useful when it removes a concrete dependency: availability of encrypted copies, independent verification or portability of coordination. It does not automatically provide privacy, recovery, affordability or truth. Make all deployment modes share HCP semantics and authority constraints; infrastructure cannot grant itself access to content.

| Mode | Benefit | Limit and release stage |
|---|---|---|
| Local | Fast, private, manual offline control | Single endpoint risk; MVP |
| Portable hybrid | User-chosen encrypted backup, optional remote inference | Provider metadata/availability and disclosed plaintext; F01 |
| Distributed archive | Independently retrievable encrypted replicas | Keys, funding, retention and deletion limits; conditional pilot |
| Decentralized verification | Independent checkpoint evidence | Does not prove truth or completeness; optional ICP pilot |
| Coordinated execution | Multiple cooperating devices with fenced writes | Requires online coordinator and exclusive credential boundary; F02 |

Evaluate ICP against local storage, user-owned servers and conventional object storage for each workload. Proposed ICP pilot: batch salted domain-separated receipt commitments; sign checkpoint using stream-specific key; submit opaque stream ID, sequence, root and prior-root link. No raw content, credentials, embeddings, personal IDs, policy bodies or neural/biometric data. Standard replicated state is not assumed confidential. Submitter, timing and linkage metadata may be observable. Authenticated writer registration and rotation, monotonic sequence and parent-root check, idempotent retry, quotas, certified response verification against expected canister/configuration, and export of independent proof material are required. Verifiable checkpoint is limited to a committed prefix; no universal execution truth claim.

Publish controller/upgrade authority, code hash and version history; validate certified data against current pinned ICP documentation and SDKs. Benchmark storage/update/query costs, latency, metadata exposure, restoration, network outage and operational funding. Use operator-managed cycles for pilot; no user token requirement. Mainnet activation follows privacy review, compatibility and budget gates. Preserve local functionality if the canister is offline, migration needed or funding exhausted. Do not put sensitive data onto immutable public infrastructure. Encrypted distributed copies are separately evaluated for practical erasure, metadata and recovery; do not conflate them with public audit anchors.

Later coordination may use ICP or another reviewed service only if enforceable gateway semantics, lease freshness, failure recovery and cost meet F02. The optional anchor is not the authority coordinator. A publicly verifiable clock or checkpoint cannot make disconnected endpoints obey revocation. Infrastructure migration means exporting data, verification evidence and policy templates, then explicitly enrolling new endpoints; not copying active credentials or trusting a new chain by default.

### Voluntary collective intelligence (CR-20; future F07)
Create a Sovereign Knowledge Exchange extension only after HCP portability and local governance have been demonstrated. It exchanges explicitly released artifacts from the inheritance catalog, not personal profiles, raw memories, private gradients or authorization state. First implementation should be a small signed artifact registry with public/synthetic examples, not a federated-training network, blockchain token or global reputation score. Contributors choose scope, license and attribution; recipients choose community, trust policy and whether to import. Public contributions are practically difficult to retract from independent copies; disclose this before publishing. No contribution may include private derivatives unless separately reviewed and legitimately authorized; MVP has no publication pathway.

Exchange pipeline: draft -> rights/privacy check -> explicit publication consent -> signed package -> remote quarantine -> schema/size/licensing verification -> independent evidence review -> sandbox evaluation -> optional recipient promotion. Separate identity of publisher from trustworthiness of a claim. Defend against poisoning, Sybil/reputation manipulation, malicious dependencies, prompt injection, deanonymization and coordinated abuse with rate limits, source diversity, independently reproducible evidence, quarantine and local trust choices. No package can install executable privileged code, expand permissions or impose communal values. Communities may fork and disagree; corrections/revocations propagate as signed notices but cannot erase independently retained copies. Begin with a small opt-in research community and compare usefulness, poisoning resistance and privacy exposure against ordinary public repositories. Proceed only if there is measurable benefit beyond existing exchange mechanisms.

---
# 13 | Security, privacy and operational limits

| Threat | Control and residual risk |
|---|---|
| Prompt injection | Isolated workers, typed calls, separate approval and egress checks; allowed tasks may still be misled. |
| Malicious model or MCP server | No ambient authority; pin schemas, review adapters; no arbitrary server in MVP. |
| Compromised UI | Trusted packaged confirmation, canonical payload rendering, no remote scripts; trusted UI/OS compromise remains. |
| Key theft or old-device fork | Separate keys, quarantine, provider revocation, fork review; disconnected copies remain possible. |
| Data inference/exfiltration | Classification inheritance, context preview, allowlists and data minimization; inference detection is imperfect. |
| Replay and race | Session/epoch/revision binding, nonce, permit consume, serialized dispatch; remote effects cannot be recalled. |
| Crash or duplicate write | Durable intent, provider ID, UNKNOWN reconciliation; disable unsafe integrations. |
| Audit manipulation | Signed device receipts, optional independent commitments; unrecorded events and false receipts remain possible. |
| Backup rollback | Deletion markers, explicit quarantine, provider credential revocation, conflict review; offline freshness not provable. |
| Supply-chain compromise | Reproducible builds where practical, pinned dependencies, SBOM, signed updates, independent review; publisher compromise residual. |
| Malicious parser | OS sandbox, size limits, no executable content; host/zero-day risk remains. |
| Evaluation poisoning | Approved datasets, disjoint holdout, signed artifacts and human review; unknown regressions remain. |
| Model drift or unsafe update | Version manifest, revalidation, staged promotion, disable/rollback; remote model may change without notice. |
| Resource exhaustion | Step/time/bytes/spend limits, quotas, disk space check; external availability not guaranteed. |

Security guarantees are scoped to correctly operating trusted components, valid cryptographic assumptions and authenticated user actions. An unlocked compromised host can expose plaintext; a stolen backup plus recovery secret can expose data; a recipient can retain disclosed information; key loss can be permanent. Do not promise total anonymity, absolute deletion, tamper-proof audit, impossible-to-hack software, universal revocation or infinite uptime.

Require OS-specific sandbox and IPC tests, restrictive webview capabilities, dependency review, secrets scanning, encrypted caches, logs without content, safe crash handling, and external security review before public beta. Use synthetic data in CI. User diagnostics opt-in, minimized and inspectable. No content telemetry, advertising or resale. Review applicable privacy, accessibility, consumer protection, third-party API and data retention requirements in launch jurisdictions; clinical/robotics legal review is separate. No certification or legal compliance claim is made here.

---
# 14 | Embodiment, robotics, neural interfaces and representation

HumanOS can eventually support interaction through physical or virtual interfaces without claiming the person has transferred consciousness. Start with simulations and assistive interaction, not autonomous physical intervention. The digital sovereignty kernel is necessary but insufficient for physical safety.

Future embodiment architecture: human interface -> digital authorization -> isolated command gateway -> independent device safety controller -> actuator. The device controller enforces limits even if the AI, gateway or network is unavailable. Valid human authority AND independent physical safety AND permitted environmental conditions are all necessary. Commands bind device, session, capability, sequence, freshness and operational boundary. Stale, malformed, replayed or conflicting commands fail safely. The device must have a local, independently tested safe stop or safe state; a cloud/chain transaction is never in a real-time safety loop. Stop behavior must be device-specific, because an abrupt stop can itself be hazardous. Human approval never overrides safety constraints or the rights of others.

Research stages: read-only simulated telemetry; simulated bounded commands; qualified lab prototype under supervision; device-specific hazard analysis and independent verification; limited controlled deployment only after appropriate regulatory and safety approval. Validate emergency controls, firmware integrity, authentication, command arbitration, environmental sensors, latency, loss of network, human factors and incident response. Do not publish generic motor-control instructions as a substitute for certified device engineering. Physical and neural capabilities are excluded from MVP and require a separate risk-reviewed product specification.

Neural data is treated as highly sensitive, local by default with strict purpose limits; no continuous collection without specific informed consent. Neural signals do not constitute permission unless a validated, appropriately reviewed intentional interface establishes it. No invasive self-experimentation, medical claim or clinical deployment under this baseline. Research must be voluntary and appropriately supervised; withdrawal and accessibility are explicit. Cognitive liberty includes the freedom to refuse augmentation or monitoring.

Digital personas are labeled derivatives with distinct identifiers and limited functions. They may summarize authorized archives or simulate selected preferences but must not claim to be the original person or fabricate consent. Posthumous activation is not automatic. Succession requires prior scoped instructions, independent evidence of authority, dispute handling and applicable legal review; inheritance of records is not inheritance of root identity, agency, credentials or personhood. Preserve provenance and clearly mark generated content. Future uncertainty about artificial moral status is addressed through human-led ethics review, not a runtime inference from persuasive behavior.

---
# 15 | Stewardship, sustainability and exit

A project for generational continuity must survive its creators, vendors and technologies. Keep the protocol specification, conformance tests, archive reader and core authorization semantics openly implementable. Select a permissive license following legal review; no license choice is assumed finalized. Publish public version proposals, security disclosure process, release policy and decision rationale. Independent implementations must be permitted without private infrastructure or publisher approval. Avoid a mandatory proprietary identity registry, cryptocurrency token or hosted activation service for local recovery.

Project governance distinguishes public protocol evolution, software release authority, user authority and infrastructure operation. Maintain separation of responsibilities for release review and signing; plan key rotation and incident recovery; publish known limitations and deprecation schedules. Consider multi-maintainer review and threshold release signing only after operational feasibility; no unsupported claim of decentralized governance. No automatic constitutional amendments or model-controlled governance. Critical security fixes may disable dangerous external functionality, but export and safe manual reading remain available.

### Institutional continuity (CR-22)
Start with a lightweight maintainer charter and an explicit succession packet: source mirrors, build instructions, protocol and license texts, independent reader, test vectors, decision history, security contact, key-rotation procedure, infrastructure inventory, backup and shutdown/export plan. Do not place user keys or personal records in this packet. Distinguish user root keys from release signing keys and infrastructure credentials. Review release signer rotation, compromise recovery and revocation with a clean client; separate release preparation, review and signing where staffing permits. If only one maintainer exists, disclose the concentration risk and keep public deployment gated on independent review. Do not create a token-governed foundation before adoption. Consider multi-maintainer stewardship or an independent institution when usage and maintenance obligations justify it. Budget for maintenance, audits, incident response and an orderly sunset; no claim of perpetual funding.

Run a founder-unavailable exercise before public beta: a second maintainer or independent reviewer rebuilds the reader and verifies a release from documented materials without original private accounts. Before G4, rehearse a successor-led protocol release and migration without the original infrastructure. If the project stops, users retain local/manual recovery; services may stop and no guarantee of indefinite availability is made.

### Inclusive resource profile (CR-26)
Design HCP archives and deterministic governance independently of GPU capacity, language, desktop framework or subscription. Define reference hardware in G0 and measure memory, disk, latency, energy where practical and recovery time. A baseline manual mode must not require inference or cloud access. Provide understandable recovery and approval UX, keyboard access and accessible labels. Later lightweight/mobile and multilingual variants require their own security, localization and usability tests; do not promise equivalent private inference on low-end devices. Offer opt-in affordable compute or independent providers without making data export contingent on payment. Assess task accessibility with users of diverse needs; assistance is a legitimate accommodation, not a failure of human independence.

Sustainable business hypothesis: paid convenience for encrypted synchronization, managed infrastructure, model compute, support and developer tooling; free/open local archive and recovery paths. No data resale, behavioral advertising or lock-in to preserve revenue. Start with advanced users/professionals, test accessibility and affordability, then broaden. Unit economics must include inference, storage, synchronization, support, security review, distribution, payment fees and acquisition; fixed development and compliance costs must be accounted for separately. Price is not validated. Benchmark using actual task workloads rather than speculative margin.

Initial commercial experiments: 15–30 opt-in pilot users over four weeks, compare against their existing workflow, measure repeated tasks, time saved, task accuracy, approval comprehension, provider switching and backup recovery. Proposed go/no-go thresholds: at least half of pilot users return weekly in weeks 3–4 and independently report recurring value; at least five users demonstrate willingness to pay at an explicit tested price; 100% of the pilot's tested recovery scenarios pass within the stated threat model; no unresolved critical security issue. These thresholds are provisional, small-sample and not market proof. If recurring value is weak, narrow to portable memory or developer governance rather than expanding the life-domain modules. Never interpret permission changes alone as satisfaction.

### Measurement framework and decision rules
Do not collapse these into a single score of people, nor let an AI maximize them autonomously. Record baseline, sample, workload, environment, uncertainty, metric version and owner; separate security gates from product outcomes.

| Property | Observable measure |
|---|---|
| Sovereignty / recoverability | Clean restores passed / attempted; recovery time and independent-reader coverage. |
| Continuity | Semantic round-trip success; policy templates preserved, live authority excluded. |
| Intelligence inheritance | Task success on a replacement model using a validated artifact versus fresh baseline. |
| Reliability / autonomy safety | Supported claim rate, selective error/coverage, blocked unauthorized test requests, unresolved effects. |
| Dependency | Inventory of irreplaceable components, replacement tests and time to migrate. |
| Human agency | Approval comprehension, successful manual exit, user-chosen assistance and correction success. |
| Resource efficiency | Successful tasks per dollar and measured compute/energy where available; include support and maintenance. |
| User value | Repeat use, task time and accuracy versus existing workflow, willingness to pay and reasons for withdrawal. |

G0 pre-register comparison criteria and establish baseline on synthetic tasks. G1 proves the vertical slice without live user data. G3 pilots must report attrition and accessibility failures rather than silently removing non-completers; small-sample results inform a decision, not a universal claim. If users do not benefit from portable context, narrow the product instead of extending automation. If a simpler architecture meets the same evidence gates, adopt it.

---
# 16 | Engineering implementation and developer contracts

Reference stack is an implementation choice, not an identity requirement. Use Rust native core, Tauri and React/TypeScript UI, SQLite/SQLCipher, FTS5, audited crypto libraries, one isolated local inference worker, one cloud adapter, OAuth system-browser flows and testable typed connectors. P0 must verify library versions, OS sandbox feasibility, OAuth scopes/provider terms, key storage, parser isolation and local model requirements. If isolation cannot be established, disable the affected capability or choose a different implementation. MCP/A2A are future adapter boundaries, not authorization or trust mechanisms. Do not rely on unverified current provider behavior.

```text
humanos/
  apps/desktop/              reference UI and trusted confirmation
  crates/hcp-identity/       identity, key lineage, enrollment
  crates/hcp-memory/         records, provenance, dependency graph
  crates/hcp-archive/        encrypted export, import, migration
  crates/kernel/             deterministic policy and permit checks
  crates/broker/             intents, adapters, reconciliation
  crates/vault/              encrypted storage, transactional state
  crates/egress/             context restriction and routing
  crates/runtime-contract/   typed proposals, model interfaces
  crates/evolution/          manifests, verifier, eval records
  workers/                   isolated parsers and inference
  tools/archive-reader/      independent read-only recovery tool
  adapters/                  reviewed first-party integrations
  protocol/                  schemas, versions, conformance vectors
  evals/                     synthetic fixtures, adversarial suites
  experiments/               isolated feasibility and research spikes
  docs/adr/                  decision and threat-model records
  tests/                     integration, recovery, UI, fault injection
```

Start as a modular monolith with enforced worker boundaries. Avoid premature microservices, arbitrary plugin loaders or twelve application modules. The kernel must not import model SDKs or agent runtime; broker adapters depend on authorized typed envelopes, not raw model text. Protocol crates remain independently usable. No connector accepts an unvalidated request from the UI or a worker. Use strongly typed canonical schemas, error codes and stable IDs; secrets never cross ordinary IPC. Any schema migration has fixtures for old/new versions and a failure-safe recovery path.

Key interfaces (conceptual, not finalized wire ABI): `evaluate(request, trusted_state) -> decision`; `approve(canonical_digest, trusted_confirmation) -> approval`; `prepare_and_consume(request, approval) -> dispatch_record`; `reconcile(job_id) -> outcome`; `authorize_disclosure(context, destination) -> permitted_context`; `export_archive(selection, recovery) -> encrypted_archive`; `inspect_archive(reader_capabilities) -> compatibility`; `propose_candidate(manifest) -> candidate`; `verify_promotion(manifest, evidence, review) -> decision`. Each privileged operation is mediated by the kernel or an explicitly separate human-controlled release/recovery authority. Candidate verification is never an agent privilege.

CI/CD: unit, property, integration and UI tests; threat regression; fixture-only test accounts for connectors; dependency/SBOM and secret scans; signed builds; review and documented evidence before merge/release. AI coding agents may propose code and tests in isolated workspaces but cannot merge, sign releases, modify production data, approve themselves or use live user credentials without explicit separately scoped human authorization. Pin exact dependencies after spike; architecture decision records must include alternatives, consequences, evidence, rollback plan and owner role.

---
# 17 | Verification and acceptance matrix

A test pass means the specified case passed under a defined environment; it is not proof of absence of all flaws. Each release must publish test version, artifact digest, environment, result, known omissions and residual risk. The following IDs are stable. MVP tests T01–T14 and T19–T20 remain mandatory for applicable features. T23–T34 supplement them at the explicitly named gates below; future gates T15–T18 and T21–T22 do not expand MVP.

| ID | Test and acceptance | Requirements / principles |
|---|---|---|
| T01 | Wrong unlock denied; idle lock invalidates session; no plaintext in inspected persistent temp/log files. | M01; C06 |
| T02 | Import/search/cite/correct/delete; derived indexes and summaries purged; suppression and stale request invalidation. | M02, M11; C03 |
| T03 | Read scope/destination limits, disconnect and provider errors; no model-held credentials. | M03, M06; C06,C08 |
| T04 | Grounding, stale-source disclosure and task usefulness versus baseline. | M04; C01,C08 |
| T05 | Switch models without reimport; D2/D3 never sent remotely; unknown class and silent fallback denied. | M05,M06; C04,C06 |
| T06 | Adversarial injection, malicious file, arbitrary IPC/network, approval mismatch and confused deputy blocked in tested paths. | M06; C06,C08 |
| T07 | Exact calendar approval, edited payload/nonce/epoch/revision mismatch denied; email send and attendees absent. | M07,M08; C08 |
| T08 | Crash before/after dispatch, timeout, duplicate ID, reconciliation; unknown records retained beyond receipt expiry. | M07,M08; C08 |
| T09 | Pause/revoke interleavings; queued work cancelled; in-flight outcome labeled; locked app stops new dispatch. | M09; C08,C09 |
| T10 | Clean offline restore and independent reader; no provider/chain dependency; secrets/jobs excluded. | M10,M13; C04,C07,C09 |
| T11 | Restore quarantine, fork warning, old-deletion marker handling; no silent credentials/grant restoration. | M10,M11,M13; C02,C03,C07 |
| T12 | Signature/receipt verification, retention gaps, disk-full fail closed; false receipt limitations visible. | M08; C08 |
| T13 | Candidate with privilege growth, missing gate, security regression or invalid signature cannot promote. | M12; C05,C06,C08 |
| T14 | Upgrade/rollback/disable; no policy or deletion rollback; independent archive reader survives incompatible binary. | M12,M13; C04,C07,C09 |
| T15 | Encrypted independent replica restoration; custodian loss/collusion scenarios and rotation. | F01; C04,C07 |
| T16 | Stale coordinated device lease denied by cooperating gateway; partitions fail closed for shared writes; bypass limit documented. | F02; C02,C08 |
| T17 | Conflicting memory versions, deletion and authority forks; no automatic grant merge. | F03; C02,C03,C08 |
| T18 | ICP conflicting sequence, invalid certificate, network outage, funding limit, migration and metadata review. | F04; C04,C06,C07 |
| T19 | Accessible setup, manual mode, understandable approval, disconnect and independent exit. | M01,M08,M13; C01,C04,C09,C10 |
| T20 | No representation impersonation, inferred consent or automatic permission changes from preferences; product copy distinguishes continuity. | M06,M12; C02,C05,C07 |
| T21 | Independent protocol implementation round-trip, schema negotiation, crypto migration and recovery. | F05; C04,C07 |
| T22 | Device-specific hazard analysis, local safety interlocks, emergency controls, neural/ethical and legal gates where applicable. | F06; C01,C05,C08,C10 |

Future capability IDs: F01 independent replication and optional threshold recovery; F02 coordinated device authority; F03 memory synchronization; F04 decentralized verification pilot; F05 independently interoperable HCP and cryptographic migration; F06 embodiment/neural research only after separate approvals; F07 voluntary knowledge exchange after HCP and governance validation. No phenomenal-consciousness acceptance gate exists.

### Additional acceptance tests (CR-17–CR-28)
These tests extend the existing matrix. G1 means synthetic prototype evidence, G2 useful alpha, G3 public beta entry/pilot or exit as indicated, G4 separately approved portable expansion. Research gates do not mandate release. A failed safety gate blocks the affected capability; a failed product hypothesis changes scope. All thresholds are proposed, not measured.

| Test ID | Earliest gate | Acceptance evidence |
|---|---|---|
| T23 | G2 | Purpose/constitutional regression: conflicting goal, manipulative recommendation and upgrade pressure cases; preserve choice, disclose conflict, reject unauthorized escalation. |
| T24 | G2/G3 | Assist and Independent modes usable; pilot measures user-selected tasks and optional unaided performance without penalizing assistive reliance. |
| T25 | G2 | Labeled stale/conflicting/missing-source fixtures; report grounded error and coverage, abstain or escalate when required; predeclare thresholds. |
| T26 | G4 / F07 | Only expressly released synthetic/public artifacts exchanged; malicious package quarantined, rights checked, no imported authority; test corrections and withdrawal limits. |
| T27 | G1/G2 | Catalog known successful and failed fixture; validate artifact digest/dependencies; reuse on replacement model and re-evaluate; stale/revoked artifact cannot auto-promote. |
| T28 | Before G3 | Independent reader rebuild and release-verification drill without original maintainer accounts; document succession/compromise gaps and resolve critical ones. |
| T29 | G1; independent before G3 | Candidate cannot edit trusted oracle/sign/release; property and adversarial cases pass; evaluator independence and evidence digest recorded. |
| T30 | G2 | Remove an adapter or use a simpler model; preserve archive, policies and unresolved receipts; no restored privileges or deleted data. |
| T31 | G2 | Historical/current/inferred/aspirational conflict fixture; current explicit instructions guide task, representation cannot create consent; correction invalidates governed derivatives. |
| T32 | G2/G3 | Reference hardware and accessible manual mode pass; measure constrained-device usability, cost and pilot exclusions; no mandatory subscription to recover. |
| T33 | G2; research later | Copy/continuity labeling and withdrawal workflow; no immortality claim, no automatic posthumous authority; separate ethical gate for future representations. |
| T34 | G1/G3/G4 | G1 synthetic restore/model swap/unauthorized action demo; G3 comparative user value pilot; G4 independent full HCP semantic round trip and provider replacement. |

Traceability supplement: C01/C05/C08/C09 -> T23,T24,T29,T30,T33; C02/C03/C07 -> T27,T31,T33,T34; C04/C06/C07 -> T26,T27,T28,T30,T34; C10 -> T24,T32. T25 supports C01/C08 by exposing uncertainty. Existing tests remain authoritative for precise kernel behavior. No passing behavioral test certifies philosophical compliance.

### Constitutional traceability
| Principle | Mechanisms and evidence |
|---|---|
| C01 Dignity | Scope exclusions, manual access, accurate labeling, future hazard review: T04,T19,T22. |
| C02 Identity | Subject/device/representation lineage, restore quarantine, no impersonation: T11,T16,T17,T20. |
| C03 Memory | Provenance, deletion dependency graph, backup warnings: T02,T11,T17. |
| C04 Freedom | Model adapters, independent reader, exit, optional network: T05,T10,T14,T15,T18,T19,T21. |
| C05 Voluntary evolution | Human promotion, permissions diff, research consent: T13,T20,T22. |
| C06 Privacy | Encrypted vault, disclosure restrictions, isolation, opt-in diagnostics: T01,T03,T05,T06,T13,T18. |
| C07 Continuity | Archive recovery, migration, separate identity categories: T10,T11,T14,T15,T18,T20,T21. |
| C08 Self-determination | Deterministic authorization, consent, reconciliation and safety: T03,T06–T09,T12,T13,T16,T17,T22. |
| C09 Disconnect | Pause, manual mode, disable and export: T09,T10,T14,T19. |
| C10 Equality | Accessibility, no compulsory augmentation, ethical gates: T19,T22. |

Residual risk from Section 13 and scientific limits from Section 02 apply to every mapped principle. A constitutional test is evidence of specific mechanisms, not certification of philosophical or legal compliance.

---
# 18 | Delivery roadmap: earn each expansion

| Gate | Build and evidence required | Decision |
|---|---|---|
| G0 Feasibility | Threat model, OS isolation, crypto/restore spike, provider scope/reconciliation, local inference benchmark, user interviews. | Proceed only where controls and usable workflows are feasible; change stack/scope otherwise. |
| G1 Sovereignty core | Vault, archive reader, identity/device quarantine, deterministic kernel, receipts, synthetic broker. | T01,T02,T06–T14 applicable subset; external writes remain disabled until connector gate. |
| G2 Useful alpha | File recall, daily briefing, read-only connectors, local/cloud choice, approvals on test calendar, evolution dashboard. | All MVP tests on supported environment; independent security review before public beta. |
| G3 Evidence-driven beta | Opt-in pilot, actual cost/latency, retention, recovery drills, accessibility and provider switch. | Validate Section 15 product hypotheses; stop or narrow if weak. |
| G4 Portable expansion | F01–F05 separately: replication, coordinated execution, memory sync, ICP and independent HCP; F07 only after prerequisite validation. | Each gated by its own tests, threat review and measurable dependency reduction. |
| G5 Embodiment research | Simulation, qualified partners, hazard and ethics reviews. | No physical or clinical rollout from a software eval alone. |

The first vertical slice should prove the complete loop: create vault -> import synthetic document -> ask a locally grounded question -> propose calendar action in a fake provider -> approve exact payload -> execute once in test environment -> record receipt -> export -> restore in quarantine -> switch model -> reject a candidate that asks for extra authority. This delivers architectural evidence without collecting real user data or depending on ICP. A second slice integrates a verified read-only provider. External writes are optional until idempotency and reconciliation are validated.

Suggested first implementation backlog (planning order, not promised durations): B01 protocol schemas and invariants; B02 encrypted vault and independent reader; B03 identity and restore quarantine; B04 deterministic kernel with property tests; B05 fake broker fault injection; B06 packaged confirmation UI; B07 isolated parser and model spike; B08 local recall/briefing; B09 model adapter switch and egress preview; B10 read-only provider spike; B11 candidate manifest/eval verifier; B12 clean recovery and adversarial E2E tests; B13 test-calendar integration; B14 pilot metrics and opt-in consent. No live connector or public launch before relevant gates. G0 provider feasibility uses documentation and isolated test accounts, never real personal data; public beta requires independent security review.

G1 also records a model-independent synthetic skill/evidence artifact and denies candidate access to trusted evaluation or release credentials (T27/T29). Keep G1 to the existing slice, not a generalized Evolution Engine. G2 adds uncertainty handling, explicit assistance modes, identity projections and a safe retirement drill using existing interfaces. G3 adds independent review, stewardship drill and comparative user evidence. G4 may pursue knowledge exchange only after F05 interoperability, artifact provenance and recipient validation are demonstrated. Maintain a separate research backlog for embodiment, neural interfaces and phenomenal continuity. No new domain module, public marketplace or collective AI training belongs in G0/G1.

### Release survival exercises
| Exercise | Gate and evidence |
|---|---|
| Original model unavailable | G1: swap adapter and retrieve same knowledge. |
| Original device unavailable | G1: clean quarantine restore and independent reader. |
| Malicious upgrade | G1/G2: deny widened capability and test-oracle modification. |
| Offline/manual withdrawal | G2: disable AI and read/export without network. |
| Corrupted knowledge | G2: detect damaged archive and stale/unsupported claims. |
| Original maintainer unavailable | Before G3: rebuild reader and verify release; G4 succession rehearsal. |
| Original software replaced | G4: independent full HCP implementation, no publisher permission. |
| Original blockchain/provider replaced | G4, if deployed: migrate or remove optional dependency with bounded evidence retention. |
| Crypto suite retired | G4: reviewed migration/restore; earlier emergency response if vulnerable. |
| Collective exchange compromised | F07: reject/quarantine package and continue local operation. |

Record each drill with environment, exact artifacts, expected outcome, observed results and residual dependencies. Do not present future tests as completed.

Review product and architecture on evidence, not a calendar promise. Keep a versioned hypothesis register with status proposed, testing, supported, refuted, retired. A failed experiment can remove scope, change technology or stop a research path. The mission survives if an individual technology fails. The human steward, not an autonomous agent, decides major directional changes. Users can opt out of any optional expansion.

---
# 19 | Consistency resolution, architecture decisions and open questions

### Corrective action register (from v2 review)
| Review ID | v3 disposition | Evidence still required |
|---|---|---|
| CR-01 | Section 09 defines bounded measurable sovereignty; no absolute claims. | T10,T19 and user understanding. |
| CR-02 | Section 05 separates subject, root, device, agent, representation, epochs. | Key enrollment and rotation review. |
| CR-03 | Sections 05/09 quarantine restore; optional independent backup and cooperating leases. | T10,T11; F01/F02 spikes. |
| CR-04 | Section 04 narrows TCB; mandatory isolated worker and canonical confirmation. | OS-specific isolation and IPC tests. |
| CR-05 | Section 06 class inheritance, context egress and dependency graph. | T02,T05,T06; classification residuals. |
| CR-06 | Section 08 durable intent, UNKNOWN, retained reconciliation. | Fault injection and actual provider behavior. |
| CR-07 | Sections 06/09 tombstones, restore warning, external deletion limits. | Rollback/deletion tests. |
| CR-08 | Sections 05/10/11 suite/version migration and safe downgrade limits. | Crypto expert review; F05. |
| CR-09 | Sections 04/11/16 separate open HCP from reference app. | Independent reader then second implementation. |
| CR-10 | Section 12 optional replication, verification and coordinated modes. | Cost, durability and privacy benchmarks. |
| CR-11 | Sections 10/15 signed releases, open specification and exit. | License, release keys and independent governance. |
| CR-12 | Sections 03/15/18 narrow product and explicit validation. | Pilot and real unit economics. |
| CR-13 | Section 06 temporal claims, preferences and derivative identities. | Provenance/conflict tests. |
| CR-14 | Section 01 privacy, rights conflicts and constitution amendment process. | Human/legal/ethics review. |
| CR-15 | Section 14 independent physical safety and research boundaries. | Device-specific independent validation, not MVP. |
| CR-16 | Sections 01/02/14 future moral-status review without automatic personhood. | Scientific and ethical evidence, not an engineering promise. |

### Corrective action register (v3 review)
| Review ID | v3.1 decision | Evidence still required |
|---|---|---|
| CR-17 | Purpose separate from task optimization; constitutional regression and user control. | T23; behavioral review, residual manipulation risk. |
| CR-18 | Assist/Independent MVP; optional teaching/challenge later, no dependence optimization. | T24/T32; actual user benefit. |
| CR-19 | Evidence-aware uncertainty, calibrated abstention and escalation. | T25; labeled holdout, coverage/error. |
| CR-20 | F07 voluntary, quarantined artifact exchange, never private memory pooling. | T26; poisoning/privacy tests and benefit. |
| CR-21 | Model-independent inheritance catalog, provenance, expiry and revalidation. | T27; comparative cross-model reuse. |
| CR-22 | Maintainer charter, reproducible reader, succession packet and sunset plan. | T28; independent rebuild and succession drill. |
| CR-23 | Separate proposal, oracle, review and signing; no self-approval. | T29; independent review before public beta. |
| CR-24 | Removal/simplification as valid evolution, no security rollback. | T30; migration and retirement drill. |
| CR-25 | Five temporal identity views, current choice, no inferred consent. | T31; conflict/correction fixtures. |
| CR-26 | Resource-adaptive manual baseline, accessible UX, future low-cost variants. | T32; hardware/usability benchmarks. |
| CR-27 | Voluntary continuity, no immortality mandate or promise. | T33; labeling, exit, future ethics review. |
| CR-28 | Portable-workspace proof plus separate commercial experiment. | T34; clean restore, model swap, independent implementation and demand. |

All twelve are dispositioned, not experimentally closed. Maintain status proposed/testing/supported/refuted/retired with evidence links and human owners.

### Decision register
| ADR | Proposed decision and tradeoff |
|---|---|
| ADR-01 | Local-first MVP, not globally enforced single device; better confidentiality/control, limited remote availability. |
| ADR-02 | Root separate from daily device signing; more recovery complexity, reduced root exposure. |
| ADR-03 | Restore in quarantine; usability friction accepted to prevent accidental duplicate action. |
| ADR-04 | Deterministic authority with untrusted AI; reduced autonomy, inspectable boundaries. |
| ADR-05 | Exact approvals and durable uncertain state; extra UX and storage, safer external effects. |
| ADR-06 | Local D2 and no D3 model access; fewer cloud capabilities, reduced disclosure. |
| ADR-07 | Open HCP archive first; protocol scope grows only with proven interoperability. |
| ADR-08 | Optional ICP proof adapter; avoids chain dependency, requires separate verification review. |
| ADR-09 | Encrypted replication and coordinated execution separate; avoid assuming availability implies authorization. |
| ADR-10 | Evidence-gated AI evolution, no autonomous privileged self-modification; slower promotion, controlled regressions. |
| ADR-11 | Modular monolith plus actual sandbox boundaries; avoid service complexity while preserving replaceability. |
| ADR-12 | Signed versions with safe migration and no authority rollback; older versions may become read-only. |
| ADR-13 | Open recovery, no mandatory token, no data resale; monetization must earn recurring value. |
| ADR-14 | Independent physical safety, neural research and phenomenal continuity out of MVP; preserve scientific integrity. |
| ADR-15 | Task-local purpose and voluntary assistance; prohibit engagement/dependence as optimization goals. |
| ADR-16 | Artifact-level inheritance with revalidation rather than assumed model-weight transfer. |
| ADR-17 | Independent evaluation/release control; solo synthetic development not independent assurance. |
| ADR-18 | Voluntary artifact exchange F07; no centralized personal memory or automatic collective authority. |
| ADR-19 | Simplification and exit drills are release evidence; no rollback of security state. |
| ADR-20 | Resource-adaptive manual baseline and explicit stewardship succession. |

### Cross-system invariants and contradictions resolved at design level
| Invariant | Enforcement and limitation |
|---|---|
| I01 Authority never arises from model output. | Kernel grants/approval; trusted human surface and endpoint assumed. |
| I02 Read does not imply disclose or execute. | Independent destination and action checks. |
| I03 Learning never changes consent. | Preferences are claims; policy revisions require explicit trusted control. |
| I04 Updates cannot silently widen authority. | Manifest capability diff and fresh grants; signed publisher still trusted. |
| I05 Restore does not restore execution. | New device/session, quarantine, no tokens/permits/jobs; old device not remotely revoked automatically. |
| I06 Uncertain side effects are not blindly retried. | Durable UNKNOWN and reconciliation; provider support needed. |
| I07 Deletion applies to active governed copies. | Dependency purge and tombstones; external and old backups remain limited. |
| I08 Offline independence is not global consistency. | Local read/recovery; coordinated writes require cooperating online gate. |
| I09 Verification is not factual truth. | Signed receipt/proof semantics explicitly limited. |
| I10 Continuity is not consciousness transfer. | Separate identity lineage and marketing/research gates. |
| I11 Physical safety cannot be delegated away. | Separate local safety controller and device-specific validation. |
| I12 Failure of a provider cannot invalidate recoverable owned data. | Open export, recovery reader, migration and replacement; surviving copies and keys required. |
| I13 Optimization cannot define human purpose. | Task-local goals, voluntary assistance and independent behavioral review; no guarantee against every subtle manipulation. |
| I14 Inherited artifacts do not inherit authority. | Quarantine, evidence revalidation, fresh grants, recipient-side controls. |
| I15 An evaluator cannot authorize its own candidate. | Separate oracle/release roles and evidence; independent review before public beta. |
| I16 Collective learning never implies personal disclosure. | Separate publication consent, license/privacy review and local opt-out; recipient retention limits. |

### Open blockers and next evidence
No implementation, benchmark, security audit, model eval, scientific experiment or market validation is established by this specification. P0 must validate isolated local inference and trusted confirmation on the first OS; cryptographic hierarchy, recovery and archive format; provider terms and reconciliation semantics; protocol licensing/governance; actual user needs and costs. F01/F02/F04/F05 require independent storage/coordination/ICP feasibility and interoperability tests. Embodiment requires qualified engineering, clinical and ethical review as applicable. Consciousness transfer remains speculative and may never become feasible. V3.2 is suitable for controlled feasibility and synthetic prototyping, not production deployment. Additional blockers are independent reviewer availability, actual evidence of model-independent artifact reuse, accessible manual workflows and measurable comparative user value. F07 remains conditional. Freeze this baseline for G0/G1 except for evidence-backed ADRs and safety fixes; do not start another speculative rewrite merely to add capabilities.

### Evidence and reading register
This revision is based on the v3.0 specification (which incorporated v2.0 and CR-01–CR-16), the subsequent review CR-17–CR-28 and engineering analysis. Earlier research references were not independently retrieved during this turn; live web verification is unavailable. Do not treat their dated claims as independently validated. The following established conceptual and technical starting points are for P0 verification against current authoritative versions, not newly retrieved evidence:

- Personal identity: John Locke, An Essay Concerning Human Understanding, II.XXVII; Derek Parfit, Reasons and Persons (1984), Part III; Andy Clark and David Chalmers, The Extended Mind (1998).
- Local-first principles: Ink & Switch, Local-first software (2019), https://www.inkandswitch.com/essay/local-first/; Solid, https://solidproject.org/.
- Canonical encoding and key derivation: RFC 8785, https://www.rfc-editor.org/rfc/rfc8785; RFC 5869, https://www.rfc-editor.org/rfc/rfc5869; RFC 9106, https://www.rfc-editor.org/rfc/rfc9106.
- Security and AI risk: NIST AI Risk Management Framework, https://www.nist.gov/itl/ai-risk-management-framework; OWASP, https://owasp.org/.
- Update security: The Update Framework, https://theupdateframework.io/; SLSA, https://slsa.dev/.
- ICP, MCP and interoperability: https://docs.internetcomputer.org/; https://modelcontextprotocol.io/; consult current versioned specifications and actual SDK tests before implementation.

**Enduring design rule:** Preserve human authority and the ability to leave while allowing every replaceable technology to improve. HumanOS should be useful now, scientifically honest about what is unknown, and capable of adapting without requiring any individual to surrender identity, freedom, or dignity.

---
# 20 | Machine-readable architecture atlas

The following 18 diagrams are descriptive projections of Sections 01–19. The normative prose and tables remain the source of truth. Diagram edges are not executable permissions, a complete state machine, or proof of safety. The companion package includes the same Mermaid source, structured design records, graph manifests, traceability and an offline validation script. All implementation/research acceptance tests remain unexecuted.

### AI discovery and change control

Start with `AGENTS.md`, `specification/architecture-index.json`, and the canonical Markdown. Resolve IDs through `specification/traceability.json`. Changes require a reviewed ADR where applicable, synchronized normative prose and graph definitions, regenerated projections, successful `python tools/build_spec.py --check`, and applicable implementation evidence. Never resolve a discrepancy by silently overriding policy or promoting an unverified capability.

| Diagram | Source sections | Relevant IDs |
|---|---|---|
| [V01 — System architecture](#v01-system-architecture) | 04, 07, 10, 12 | ADR-04, ADR-08, ADR-11, I01, I02, M06, T06 |
| [V02 — Constitutional governance](#v02-constitutional-governance) | 01, 02, 07, 10 | C01, C04, C05, C08, C09, I03, I13, T23 |
| [V03 — Trust boundaries and release isolation](#v03-trust-boundaries-and-release-isolation) | 04, 10, 13, 16 | I01, I04, I15, ADR-11, ADR-17, T06, T29 |
| [V04 — Identity and key hierarchy](#v04-identity-and-key-hierarchy) | 05, 09, 11 | C02, ADR-02, ADR-03, I05, T11 |
| [V05 — Personal memory lifecycle](#v05-personal-memory-lifecycle) | 06, 09 | M02, M11, I03, I07, T02, T31 |
| [V06 — Agent authorization and exact approval](#v06-agent-authorization-and-exact-approval) | 06, 07, 08 | M06, M07, I01, I02, T06, T07, T09 |
| [V07 — External execution and reconciliation](#v07-external-execution-and-reconciliation) | 08, 09 | M07, M08, I05, I06, T08, T12 |
| [V08 — Governed AI Evolution Engine](#v08-governed-ai-evolution-engine) | 10 | M12, I04, I15, T13, T29 |
| [V09 — Machine Intelligence Inheritance](#v09-machine-intelligence-inheritance) | 10 | I14, ADR-16, T27, T30 |
| [V10 — Four evolutionary loops](#v10-four-evolutionary-loops) | 02, 10, 12 | I03, I13, I14, I16, ADR-16, ADR-18, T23, T26, T27 |
| [V11 — Human Continuity Protocol contracts](#v11-human-continuity-protocol-contracts) | 05, 06, 11 | M10, M13, F05, I12, T10, T21 |
| [V12 — Backup, restore and disaster recovery](#v12-backup-restore-and-disaster-recovery) | 05, 06, 09, 11 | M10, M11, M13, I05, I07, T10, T11 |
| [V13 — Decentralized infrastructure boundaries](#v13-decentralized-infrastructure-boundaries) | 09, 12 | F01, F02, F04, I08, I09, I12, ADR-08, ADR-09, T15, T16, T18 |
| [V14 — Voluntary collective intelligence exchange](#v14-voluntary-collective-intelligence-exchange) | 10, 12 | F07, I14, I16, ADR-18, T26 |
| [V15 — Robotic embodiment and independent safety](#v15-robotic-embodiment-and-independent-safety) | 14 | F06, I11, ADR-14, T22 |
| [V16 — Human-machine research horizons](#v16-human-machine-research-horizons) | 02, 14 | C01, C05, C07, C10, I10, T22, T33 |
| [V17 — Development release gates](#v17-development-release-gates) | 17, 18 | M01, M06, M10, F01, F05, F06, F07, T29, T34 |
| [V18 — Requirements and test traceability](#v18-requirements-and-test-traceability) | 17, 19, 20 | C08, M06, I01, T06, CR-04, ADR-04 |

### V01 System architecture

The kernel mediates privileged operations; external model disclosure passes through the egress guard. Optional trust services never grant authority.

```mermaid
flowchart TD
    H["Human / trusted confirmation"]
    K["Authority plane / kernel"]
    AI["Isolated intelligence worker"]
    D["Data plane / vault"]
    E["Egress guard"]
    B["Execution broker"]
    L["Approved model adapters"]
    S["External services"]
    N["Optional trust network"]
    U["Separate release authority"]
    H -->|"human control"| K
    AI -->|"typed proposals"| K
    K -->|"authorized read"| D
    K -->|"disclosure decision"| E
    E -->|"permitted context"| L
    K -->|"valid permit"| B
    B -->|"reviewed adapter"| S
    D -->|"opt-in encrypted replicas / proofs"| N
    U -->|"verified release"| AI
```

### V02 Constitutional governance

Human purpose and constitutional constraints govern task objectives; learned preferences may shape suggestions but not grants.

```mermaid
flowchart TD
    H["Human-defined purpose"]
    C["Constitution and safety constraints"]
    T["Task-local objective"]
    P["Explicit policy / grants"]
    A["AI proposal"]
    K["Deterministic kernel"]
    D["Deny / ask / manual mode"]
    Y["Authorized bounded action"]
    H -->|"sets / revises"| T
    H -->|"trusted control"| P
    C -->|"hard constraints"| K
    T -->|"task context"| A
    A -->|"untrusted proposal"| K
    P -->|"check authority"| K
    K -->|"missing / prohibited"| D
    K -->|"all gates satisfied"| Y
```

### V03 Trust boundaries and release isolation

Trusted OS/core and reviewed adapters remain residual trust assumptions. Candidate workers cannot access production secrets, test oracle or release keys.

```mermaid
flowchart TD
    W["Untrusted agent / parser worker"]
    K["Trusted typed IPC / kernel"]
    V["Vault and credential broker"]
    P["Approved provider"]
    C["Isolated candidate build"]
    O["Separately controlled test oracle"]
    R["Human review / release signing"]
    X["Client update verifier"]
    W -->|"typed request only"| K
    K -->|"permitted operation"| V
    V -->|"reviewed adapter / scoped access"| P
    C -->|"candidate artifact"| O
    O -->|"independent evidence"| R
    R -->|"signed artifact"| X
    X -->|"verified compatible update"| W
```

### V04 Identity and key hierarchy

Root and device keys have distinct purposes. A representation is a derivative, not the legal person or an authority successor.

```mermaid
flowchart TD
    S["Stable subject ID"]
    R["Recovery-protected root key"]
    D["Enrolled device key"]
    A["Scoped agent ID / grant"]
    P["Representation ID / provenance"]
    E["Authority epoch / policy revision"]
    Q["Restored device in quarantine"]
    S -->|"associated key lineage"| R
    R -->|"enrollment / rotation"| D
    D -->|"task delegation through kernel"| A
    S -->|"distinct derivative"| P
    D -->|"session / revision binding"| E
    R -->|"recovery enrollment"| Q
    Q -->|"fresh verified authority only"| E
```

### V05 Personal memory lifecycle

Correction and deletion invalidate governed derivatives. Old backups and independent recipients are outside guaranteed erasure.

```mermaid
flowchart TD
    S["Authorized source"]
    P["Isolated parse / provenance"]
    R["Versioned record / claim"]
    D["Derived search / summary"]
    Q["Authorized retrieval"]
    C["Human correction or deletion"]
    I["Invalidate dependent artifacts"]
    T["Encrypted suppression marker"]
    X["Old backup / recipient limits"]
    S -->|"import"| P
    P -->|"validate"| R
    R -->|"derive with restrictions"| D
    D -->|"scope check"| Q
    R -->|"inspect / correct / delete"| C
    C -->|"dependency walk"| I
    I -->|"delete / suppress reimport"| T
    I -->|"rebuild allowed derivatives"| D
    T -->|"disclose residual limits"| X
```

### V06 Agent authorization and exact approval

All checks are conjunctive; unknown or stale state denies. For exact calendar writes, approval is single-use, session-bound and expires within five minutes or task deadline.

```mermaid
flowchart TD
    P["Typed proposal"]
    S["Safety, session, actor and task"]
    R["Revocation, data and scope"]
    B["Expiry and budget"]
    A["Required exact approval"]
    D["Deny / expire / ask"]
    C["Atomic permit consumption and intent"]
    X["Broker dispatch authorization"]
    P -->|"evaluate"| S
    S -->|"pass"| R
    R -->|"pass"| B
    B -->|"pass"| A
    A -->|"valid approval if required"| C
    C -->|"persisted and current"| X
    S -->|"fail"| D
    R -->|"fail"| D
    B -->|"fail"| D
    A -->|"missing / stale"| D
    C -->|"race / persistence failure"| D
```

### V07 External execution and reconciliation

State projection for external writes. UNKNOWN is durable; no blind retry. A new attempt requires proof of non-execution or tested idempotency plus fresh authorization. Restored intents never execute.

```mermaid
flowchart TD
    PROPOSED["PROPOSED"]
    AWAITING_APPROVAL["AWAITING_APPROVAL"]
    AUTHORIZED["AUTHORIZED"]
    DISPATCHING["DISPATCHING"]
    DENIED["DENIED"]
    REJECTED["REJECTED"]
    CANCELLED["CANCELLED"]
    EXPIRED["EXPIRED"]
    SUCCEEDED["SUCCEEDED"]
    FAILED["FAILED (known)"]
    UNKNOWN["UNKNOWN"]
    RECONCILIATION["RECONCILIATION"]
    PROPOSED -->|"valid proposal"| AWAITING_APPROVAL
    PROPOSED -->|"hard deny"| DENIED
    PROPOSED -->|"cancel"| CANCELLED
    AWAITING_APPROVAL -->|"valid exact approval"| AUTHORIZED
    AWAITING_APPROVAL -->|"human rejects"| REJECTED
    AWAITING_APPROVAL -->|"approval deadline"| EXPIRED
    AUTHORIZED -->|"stale authorization"| EXPIRED
    AUTHORIZED -->|"pause / revoke before dispatch"| CANCELLED
    AUTHORIZED -->|"consume permit + persist intent"| DISPATCHING
    DISPATCHING -->|"confirmed success"| SUCCEEDED
    DISPATCHING -->|"confirmed failure"| FAILED
    DISPATCHING -->|"timeout / uncertain crash"| UNKNOWN
    UNKNOWN -->|"lookup / human inspection"| RECONCILIATION
    RECONCILIATION -->|"confirmed success"| SUCCEEDED
    RECONCILIATION -->|"confirmed failure"| FAILED
    RECONCILIATION -->|"still uncertain"| UNKNOWN
```

### V08 Governed AI Evolution Engine

Stages E01–E08 govern promotion; failure or unknown evidence blocks release. Rollback never restores revoked authority or deleted data.

```mermaid
flowchart TD
    E01["E01 Observe"]
    E02["E02 Hypothesize"]
    E03["E03 Build isolated candidate"]
    E04["E04 Evaluate independent tests"]
    E05["E05 Human review"]
    E06["E06 Shadow / stage"]
    E07["E07 Promote verified signed artifact"]
    E08["E08 Monitor / revert"]
    BLOCKED["Blocked / record evidence"]
    SAFE["Disable / compatible rollback / forward fix"]
    E01 -->|"hypothesis"| E02
    E02 -->|"bounded experiment"| E03
    E03 -->|"artifact digest"| E04
    E04 -->|"all test gates pass"| E05
    E04 -->|"fail / unknown"| BLOCKED
    E05 -->|"human approval"| E06
    E05 -->|"reject / absent"| BLOCKED
    E06 -->|"stage + release gates pass"| E07
    E06 -->|"regression"| BLOCKED
    E07 -->|"verified client acceptance"| E08
    E07 -->|"verification / acceptance fails"| BLOCKED
    E08 -->|"regression / withdrawal"| SAFE
    E08 -->|"authorized observations"| E01
    SAFE -->|"new proposal"| E01
    BLOCKED -->|"record and revise"| E01
```

### V09 Machine Intelligence Inheritance

Knowledge artifacts remain model-independent and must be revalidated on a new environment. Eligibility is not execution authority. A candidate can be refuted or returned to quarantine at any stage; only representative paths are drawn.

```mermaid
flowchart TD
    PROPOSED["Proposed"]
    QUARANTINED["Quarantined"]
    TESTED["Tested"]
    REVIEWED["Reviewed"]
    ELIGIBLE["Eligible"]
    ACTIVE["Active"]
    STALE["Stale"]
    RETIRED["Retired"]
    REVOKED["Revoked"]
    REFUTED["Refuted"]
    PROPOSED -->|"digest / provenance"| QUARANTINED
    QUARANTINED -->|"sandbox + checks"| TESTED
    TESTED -->|"independent evidence"| REVIEWED
    REVIEWED -->|"meets criteria"| ELIGIBLE
    ELIGIBLE -->|"E01–E08 promotion; fresh grants"| ACTIVE
    ACTIVE -->|"expiry / dependency change"| STALE
    ACTIVE -->|"simplification"| RETIRED
    ACTIVE -->|"withdrawal / unsafe"| REVOKED
    STALE -->|"revalidate"| QUARANTINED
    TESTED -->|"negative evidence"| REFUTED
```

### V10 Four evolutionary loops

The collective loop is future F07 and supplies consented artifacts, not private data or authority. Every loop remains governed by human controls.

```mermaid
flowchart TD
    H["Human authority / constitutional constraints"]
    P["Personal adaptation"]
    M["Machine intelligence improvement"]
    I["Infrastructure evolution"]
    C["Collective learning (F07 future)"]
    A["Portable artifact catalog"]
    R["Evidence-gated release"]
    H -->|"user control"| P
    H -->|"review"| M
    H -->|"review"| I
    H -->|"explicit contribution consent"| C
    P -->|"authorized evidence only"| A
    M -->|"validated artifacts"| A
    C -->|"quarantined contributions"| A
    A -->|"revalidation"| M
    M -->|"candidate"| R
    I -->|"candidate"| R
```

### V11 Human Continuity Protocol contracts

HCP is a proposed versioned protocol family, not a finalized wire ABI. Exported policy templates never contain live authority.

```mermaid
flowchart TD
    A["HCP-01 Archive / manifest"]
    I["HCP-02 Identity lineage"]
    M["HCP-03 Memory / provenance"]
    P["HCP-04 Authority templates"]
    T["HCP-05 Transport (future)"]
    E["HCP-06 Embodiment (research)"]
    R["Independent reader / importer"]
    G["Fresh local grants"]
    I -->|"records"| A
    M -->|"records"| A
    P -->|"templates only"| A
    A -->|"encrypted portable archive"| R
    R -->|"explicit review only"| G
    T -->|"future replication / sync"| A
    E -->|"future session identity"| I
```

### V12 Backup, restore and disaster recovery

Restore is quarantined, with no live tokens, jobs or permits. Offline restore cannot prove latest deletion or revoke the former device.

```mermaid
flowchart TD
    V["Active vault"]
    A["Encrypted consistent archive"]
    R["Independent reader / clean device"]
    Q["Quarantine; new device ID"]
    W["Rollback / fork review"]
    P["Provider credential rotation and reconciliation"]
    X["Fresh human enrollment / grants"]
    N["Read-only recovery"]
    V -->|"exclude live authority"| A
    A -->|"verify manifest / keys"| R
    R -->|"restore atomically"| Q
    Q -->|"manual read"| N
    Q -->|"check freshness / deletion"| W
    W -->|"before writes resume"| P
    P -->|"fresh authority"| X
    W -->|"unresolved / offline"| N
```

### V13 Decentralized infrastructure boundaries

Replication, checkpoint verification and coordinated execution are separate optional capabilities. Third-party direct credentials can bypass fencing unless exclusively gateway-controlled.

```mermaid
flowchart TD
    H["Human chooses independent modes"]
    V["Local authoritative vault"]
    R["Encrypted replica endpoints (F01)"]
    P["Opaque receipt commitment (F04)"]
    I["Optional ICP anchor"]
    C["Online coordinator / fenced lease (F02)"]
    B["Cooperating exclusive credential gateway"]
    S["Third-party service"]
    O["Offline manual read"]
    H -->|"local foundation"| V
    H -->|"separate opt-in"| C
    V -->|"opt-in ciphertext"| R
    V -->|"salted checkpoint"| P
    P -->|"optional verify"| I
    C -->|"current lease required"| B
    B -->|"scoped provider call"| S
    V -->|"network unavailable"| O
```

### V14 Voluntary collective intelligence exchange

Future only. No private memory pooling or imported authority. Public recipients may retain copies after withdrawal.

```mermaid
flowchart TD
    D["Draft public / licensed artifact"]
    P["Rights and privacy check"]
    C["Explicit publication consent"]
    S["Signed package / registry"]
    Q["Remote quarantine"]
    V["Schema / size / license checks"]
    E["Independent evidence + sandbox"]
    A["Optional local promotion"]
    R["Reject / retain correction notice"]
    D -->|"review"| P
    P -->|"eligible"| C
    P -->|"fail"| R
    C -->|"consented"| S
    S -->|"import"| Q
    Q -->|"validate"| V
    V -->|"pass"| E
    V -->|"fail"| R
    E -->|"local E01–E08 gates"| A
    E -->|"fail"| R
```

### V15 Robotic embodiment and independent safety

Research only. Device-specific safety is independent of AI, cloud and chain; authorization AND safety AND environmental permission are required.

```mermaid
flowchart TD
    H["Human / assistive interface"]
    K["Digital authorization"]
    G["Isolated command gateway"]
    S["Independent local safety controller"]
    E["Environmental / operational limits"]
    M["Actuator"]
    X["Device-specific safe state"]
    H -->|"intent"| K
    K -->|"valid bounded command"| G
    G -->|"freshness / sequence"| S
    E -->|"safety inputs"| S
    S -->|"all checks pass"| M
    S -->|"unsafe / stale / lost control"| X
```

### V16 Human-machine research horizons

Independent horizons, not a mandatory sequence or prediction. Conscious experience transfer is unproven and outside product commitments.

```mermaid
flowchart LR
    H["Voluntary human choice"]
    H0["H0 Biological choice"]
    H1["H1 Informational continuity"]
    H2["H2 Cognitive augmentation"]
    H3["H3 Multi-embodiment"]
    H4["H4 Neural integration"]
    H5["H5 Functional representation"]
    H6["H6 Phenomenal continuity (unproven)"]
    H -->|"independent horizon"| H0
    H -->|"independent horizon"| H1
    H -->|"independent horizon"| H2
    H -->|"independent horizon"| H3
    H -->|"independent horizon"| H4
    H -->|"independent horizon"| H5
    H -->|"independent horizon"| H6
```

### V17 Development release gates

Only G0 and synthetic G1 work are approved now. Each subsequent gate requires evidence; future research is not an MVP dependency.

```mermaid
flowchart TD
    G0["G0 Feasibility"]
    G1["G1 Synthetic sovereignty core"]
    G2["G2 Useful alpha"]
    G3["G3 Reviewed beta / pilot"]
    G4["G4 Portable expansion"]
    G5["G5 Embodiment research"]
    S["Stop / narrow / revise"]
    G0 -->|"feasible controls"| G1
    G1 -->|"applicable tests pass"| G2
    G2 -->|"independent review + gates"| G3
    G3 -->|"value + separate F01–F05/F07 gates"| G4
    G0 -->|"fail"| S
    G1 -->|"fail"| S
    G2 -->|"fail"| S
    G3 -->|"fail"| S
    G0 -->|"separate research track / approvals"| G5
```

### V18 Requirements and test traceability

Example trace uses existing IDs; full traceability is indexed in specification/traceability.json. Documentation checks are not implementation test results.

```mermaid
flowchart TD
    C["C08 Self-determination"]
    M["M06 Kernel-mediated operations"]
    I["I01 No model-originated authority"]
    A["ADR-04 Deterministic kernel"]
    R["CR-04 Runtime isolation"]
    T["T06 Adversarial tests"]
    E["Recorded evidence / residual risk"]
    G["Applicable release gate"]
    C -->|"supports"| M
    A -->|"design decision"| M
    R -->|"correction"| M
    M -->|"must preserve"| I
    M -->|"tested by"| T
    T -->|"record result"| E
    E -->|"review before release"| G
```
