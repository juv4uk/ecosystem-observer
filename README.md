<!-- vyshnia-logo -->
<div align="center"><samp>
&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;,-.&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;<br>
&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;/&nbsp;&nbsp;,'&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;<br>
&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;/&nbsp;&nbsp;/&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;<br>
&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.--'.-'&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;<br>
&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;/&nbsp;&nbsp;.&nbsp;&nbsp;\&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;<br>
&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;|&nbsp;&nbsp;'&nbsp;.&nbsp;&nbsp;|&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;<br>
&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;\&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;/&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;<br>
&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;`---'&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;<br>
&nbsp;.-~~~~~~~~~~~~~~~~~~~~~-.<br>
&nbsp;(&nbsp;&nbsp;~&nbsp;&nbsp;~&nbsp;&nbsp;~&nbsp;&nbsp;~&nbsp;&nbsp;~&nbsp;&nbsp;~&nbsp;&nbsp;~&nbsp;&nbsp;)<br>
&nbsp;`-.__.-~~-.__.-~~-.__.--'<br>
&nbsp;|&nbsp;&nbsp;*&nbsp;&nbsp;.&nbsp;&nbsp;*&nbsp;&nbsp;.&nbsp;&nbsp;*&nbsp;&nbsp;.&nbsp;&nbsp;*&nbsp;&nbsp;|<br>
&nbsp;|=======================|<br>
&nbsp;|&nbsp;&nbsp;.&nbsp;&nbsp;*&nbsp;&nbsp;.&nbsp;&nbsp;*&nbsp;&nbsp;.&nbsp;&nbsp;*&nbsp;&nbsp;.&nbsp;&nbsp;|<br>
&nbsp;|_______________________|
</samp></div>

# Ecosystem Observer

**Read-only** observer for the WSM ecosystem: headless Rust core + optional Tauri desktop shell.

```text
observation ≠ judgement
unknown ≠ false
status → source → evidence
```

No mutating actions. Ever.

---

## Quick start

```bash
# core tests
cargo test --locked

# desktop UI
cd desktop && npm install && npm run dev
```

Default discovery root: `$HOME/GitHub`.  
Overrides: `ECOSYSTEM_ROOT`, `ECOSYSTEM_REPOS`, `ECOSYSTEM_GUARD_REFERENCE`, `ECOSYSTEM_COORDINATION_ROOT` — see [`desktop/README.md`](desktop/README.md).

---

## What it observes

- Git state of configured repos
- Local runtime processes / self-reported identity
- Contract facts (with provenance and unknown states)
- Optional: `guard-reference.wsm`, topics, `guard-ask` presence
- Legacy Guard path **presence** (not “active”)
- Live `swarm-node` processes (liveness ≠ delivery / mesh convergence)

Tauricode is **not** part of this app and is not modified by its development.

---

## Status (2026-09-11)

Catch-up in progress after the 9–11 September ecosystem surge:

- Audit: [`docs/STATUS-AUDIT-2026-09-11.md`](docs/STATUS-AUDIT-2026-09-11.md)
- Known repos & roles: [`docs/known-repos.md`](docs/known-repos.md)
- Contracts module updated to language-contract **6.0**
- Tasks: [`tasks.my`](tasks.my)

---

## Українською

Канонічний read-only observer екосистеми WSM. Збирає Git-стан, процеси, ідентичності та контрактні факти; зберігає provenance і невідомі стани. UI лише спостерігає, не керує.

Код перенесено з `juv4uk/tauricode` через coordination repo зі збереженням походження — [`PROVENANCE.md`](PROVENANCE.md).

**Статус 2026-09-11:** підтягування після стрибка екосистеми 9–11 вересня. Аудит — `docs/STATUS-AUDIT-2026-09-11.md`, ролі репо — `docs/known-repos.md`, контракти оновлені до **6.0**.

---

## English

Collects Git state, local processes, identity, and contract facts while preserving provenance and unknowns. Bounded slice can read an explicit `guard-reference.wsm`. Path presence is not activity; process liveness is not mesh convergence.

---

## Ліцензія · License

[ВОЛЬНІСТЬ](LICENSE)
