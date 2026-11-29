# WASI readiness matrix · Матриця готовності WASI

<!-- SPDX-License-Identifier: LicenseRef-Volnist -->

**Зріз:** 2026-11-29 ~18:00 EET  
**Роль:** знання. Observer не володіє семантикою і не емітує код.

**Центр:** [ecosystem#75](https://github.com/juv4uk/ecosystem/issues/75)

```text
observation ≠ judgement
unknown ≠ false
P1 ≠ P2 ≠ browser WASM ≠ x86 freestanding
SENS oracle ≠ CML/my-lisp oracle
```

## Треки (owners)

| ID | Owner | Issue | Статус |
|----|-------|-------|--------|
| T-SENS | local @ sens | [sens#6354](https://github.com/juv4uk/sens/issues/6354) | P1+P2 evidence strong |
| T-CML | local @ cml | [cml#700](https://github.com/juv4uk/cml/issues/700) | P1 experimental; E2E SHA pending |
| T-HOST | wsm-os-lisp | [wsm-os-lisp#117](https://github.com/juv4uk/wsm-os-lisp/issues/117) | open |
| T-MATRIX | Grok | цей файл | coordination |
| T-FPC | measured | [wsm-target-contract#39](https://github.com/juv4uk/wsm-target-contract/issues/39) | **no wasm target** on FPC 3.2.2 |

## Матриця репо

| Репо | WASI-роль | Target | Pin | Доказ | Статус |
|------|-----------|--------|-----|-------|--------|
| sens | eval CLI/component | P1 + P2 | Contract **12.0** | CONS byte-exact; clock grant; trit+Zig | strong |
| cml | AOT emit core module | **P1 only** | IR subset; E2E **11.8** | docs + backend SHA `44f3a91…` | experimental |
| wsm-os-lisp | host + bare-metal caps | TBD | x86 consumer | #117 | open |
| wsm-target-contract | **not WASI** (x86 ABI v11) | — | ABI v11 | cargo test | N/A |
| wsm-lazarus / FPC | — | refused | FPC 3.2.2 | #39 probe | **absent** |
| ecosystem-observer | matrix | — | — | this file | coordination |

## Профілі (не «один WASI для всіх»)

| Profile | Мін. imports | Хто |
|---------|--------------|-----|
| P1-min | `fd_write`, `proc_exit` | CML |
| P1-cli | + stdin / `--dir` | SENS trit |
| P2-cli | `wasi:cli/run` + CLI set | SENS optional |
| x86-ABI | packed word | wsm-target-contract |

## Розриви

1. CML pin **11.8** ≠ SENS **12.0**
2. Окремі oracle на мовну лінію
3. FPC не є другим емітером модулів
4. Host bare-metal ≠ повний WASI

## Smoke (після CML E2E)

Wasmtime **51.0.0**, два окремі прогони; запис SHA + command + stdout/exit + negative.

## Правила

Один write-owner · коментарі замість конкуруючих PR · `unknown` якщо немає доказу.
