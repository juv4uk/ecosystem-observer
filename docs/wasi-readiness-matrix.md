# WASI readiness matrix · Матриця готовності WASI

<!-- SPDX-License-Identifier: LicenseRef-Volnist -->

**Зріз:** 2026-11-29 (вечір, EET)  
**Роль цього документа:** знання для людей і агентів. Observer не володіє
семантикою SENS/CML і не емітує код.

**Центральна координація:** [ecosystem#75](https://github.com/juv4uk/ecosystem/issues/75)

```text
observation ≠ judgement
unknown ≠ false
browser WASM ≠ WASI P1 ≠ WASI P2 ≠ x86 freestanding
SENS oracle ≠ CML/my-lisp oracle
```

## Паралельні треки (owners)

| Трек | Owner | Issue | Координація |
|------|-------|-------|-------------|
| SENS WASI eval (без JS) | local @ sens | [sens#6354](https://github.com/juv4uk/sens/issues/6354) | Grok: матриця, зв’язки |
| CML AOT → wasm | local @ cml | [cml#700](https://github.com/juv4uk/cml/issues/700) | Grok: pin-розриви |
| Host + capability boundary | wsm-os-lisp | [wsm-os-lisp#117](https://github.com/juv4uk/wsm-os-lisp/issues/117) | parallel |
| x86_64 packed ABI | wsm-target-contract | README / ABI v11 | **не WASI** |
| Матриця знань | Grok | цей файл | ecosystem-observer |

## Матриця

| Репо | WASI-роль | Target | Contract / pin | Доказ (зріз) | Статус |
|------|-----------|--------|----------------|--------------|--------|
| **sens** | semantic eval CLI/component | **P1** `wasm32-wasip1` + **P2** `wasm32-wasip2` | Contract **12.0** | CONS `(A . B)\n` byte-exact у Wasmtime 51; controlled clock; `--grant-wasi-clock`; `sens-trit` P1+Zig/T5M | **сильний progress** |
| **cml** | AOT → core module | **P1 only** `wasm32-wasip1` | IR subset; E2E pin **11.8** | `docs/wasi-backend.md`; imports `fd_write`+`proc_exit`; SHA backend `44f3a91…` | experimental |
| **wsm-os-lisp** | зовнішній host + bare-metal caps | TBD | споживач x86 ABI v11 | issue #117 відкрито | not started / open |
| **wsm-target-contract** | x86_64 ABI only | — | ABI **v11** | `cargo test` | N/A для WASI |
| ecosystem-observer | матриця | — | — | цей файл | coordination |

## Фактичні артефакти (не припущення)

### SENS (з коментарів #6354)

- Runtime: Wasmtime **51.0.0**
- Witness: `(сполучити (як-є A) (як-є B))` → `28 41 20 2E 20 42 29 0A`
- P2 exports `wasi:cli/run@0.2.0`; imports io/clocks/cli/random (стандартний Rust P2 CLI)
- Clock capability **не** default; лише `--grant-wasi-clock`
- Browser path (`sens-wasm`) лишається окремим

### CML (з `docs/wasi-backend.md` + #700)

- `cargo run -- wasi <src.lisp> out.wasm` → `wasmtime run out.wasm`
- Toolchain: wasi-sdk **34.0** Clang, Wasmtime **51.0.0**
- Allowlist: `wasi_snapshot_preview1.fd_write`, `proc_exit`
- **Не** P2 component, **не** `wasi:cli/run`
- Semantic pin E2E: SENS Contract **11.8** — не 12.0

## Відомі розриви (explicit)

1. CML E2E pin **11.8** vs SENS **12.0** — не маскувати як parity.
2. SENS oracle ≠ CML oracle — спільний smoke ≠ спільна семантика.
3. P1 core module (CML) ≠ P2 component (SENS optional) — не вимагати симетрії.
4. wsm-target-contract **не** є WASI ABI.
5. wsm-os-lisp host ще без зафіксованого runtime command / capability table.

## Правила (анти-шум агентів)

1. Один write-owner на критичний шлях репо.
2. Коментарі + матриця замість конкуруючих PR на той самий файл.
3. `unknown` / `not-proven`, якщо немає SHA + команди + stdout.
4. UEFI/QEMU/FPGA/browser baselines не замінюються WASI-прогоном.

## Зовнішній контекст

- WASI 0.3 (native async) існує; екосистема свідомо лишається на P1 (+ SENS optional P2).
- WASIX / інші розширення — поза acceptance без ADR.

## Пов’язані

- [ecosystem#75](https://github.com/juv4uk/ecosystem/issues/75)
- sens#6354, sens#6355 · cml#700 · wsm-os-lisp#117
- `docs/known-repos.md`
