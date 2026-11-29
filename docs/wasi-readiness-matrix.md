# WASI readiness matrix · Матриця готовності WASI

<!-- SPDX-License-Identifier: LicenseRef-Volnist -->

**Зріз:** 2026-11-29  
**Роль цього документа:** знання для людей і агентів. Observer не володіє
семантикою SENS/CML і не емітує код.

```text
observation ≠ judgement
unknown ≠ false
browser WASM ≠ WASI P1 ≠ x86 freestanding
```

## Власники критичних шляхів

| Шлях | Власник (локальний) | Координація |
|------|---------------------|-------------|
| SENS semantic + WASI eval без JS | local @ sens | Grok: зв’язки, матриця |
| CML AOT → wasm32-wasip1 | local @ cml | Grok: розриви pin, docs |
| x86_64 ABI contract | wsm-target-contract | стабільний pin v11 |
| Host / bare-metal | wsm-os-lisp | parallel |

## Матриця

| Репо | WASI-роль | Target triple | Semantic / contract pin | Доказ | Статус |
|------|-----------|---------------|-------------------------|-------|--------|
| [sens](https://github.com/juv4uk/sens) | виконання без browser/`wasm-bindgen` | `wasm32-wasip1` (ціль) | Contract **12.0** | [sens#6354](https://github.com/juv4uk/sens/issues/6354) | in progress |
| [cml](https://github.com/juv4uk/cml) | AOT backend → WASM module | `wasm32-wasip1` | IR subset; E2E pin **11.8** | [docs/wasi-backend.md](https://github.com/juv4uk/cml/blob/master/docs/wasi-backend.md), [cml#700](https://github.com/juv4uk/cml/issues/700) | experimental |
| [wsm-target-contract](https://github.com/juv4uk/wsm-target-contract) | **не WASI** — x86_64 packed-word ABI | — | ABI **v11** | `cargo test --workspace` | N/A (окрема межа) |
| [wsm-os-lisp](https://github.com/juv4uk/wsm-os-lisp) | host / runtime endpoint | TBD | споживач ABI v11 | issues linked from sens/cml | parallel |
| ecosystem-observer | ця матриця | — | — | цей файл | coordination |

## Відомі розриви (explicit)

1. **CML WASI E2E** звіряється з SENS pin **11.8**, тоді як SENS `main` уже на **12.0**. Не оголошувати Contract 12.0 parity для `cml wasi`, доки pin і свідки не підняті.
2. **wsm-target-contract** описує x86_64 ABI; WASI layout (C/`Value` 24 bytes, I32 pointers) — інша межа. Не змішувати в один acceptance.
3. Browser WASM path у SENS і WASI Preview 1 path мають лишатися **паралельними**; злам одного не маскується успіхом іншого.

## Зовнішній контекст (2026)

- WASI **0.3** (native async у Component Model) випущений; багато toolchain ще на Preview 1 / wasip1.
- Поточний CML/SENS вибір `wasm32-wasip1` + Wasmtime — свідомо консервативний і задокументований.
- WASIX та інші розширення **не** є частиною acceptance, доки не з’явиться явний ADR.

## Правила оновлення

- Оновлювати рядок матриці лише з посиланням на issue/PR/SHA.
- `unknown` залишати, якщо доказу немає.
- Не закривати координаційні issues через «документація виглядає готовою».

## Пов’язані

- sens#6354, sens#6355  
- cml#700  
- `docs/known-repos.md` (ролі репо; WASI — доповнення, не заміна)
