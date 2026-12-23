<!-- vyshnia-logo -->
<h5 align="center"><samp>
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
</samp></h5>

# Ecosystem Observer

**Автор · Author:** [AHAPXICT](https://github.com/juv4uk)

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

## Ліцензія · ВОЛЬНОСТІ

Канонічний текст у [LICENSE](LICENSE) — п'ять речень ВОЛЬНОСТЕЙ. Він визначає принцип вільного користування, вивчення, зміни й творення нового, пам'ятання про волю іншого, недопущення влади над наступниками та прагнення залишати більше можливостей і менше залежності.

**Авторська робота власника — під ВОЛЬНОСТЯМИ; чужа робота — під її власною ліцензією.** Upstream, форки, дзеркала, імпортовані дерева, бібліотеки, залежності, сторонні тексти, дані, моделі й медіа зберігають свої LICENSE, COPYING, NOTICE, SPDX, copyright та атрибуцію. Сам факт розміщення в нашому репозиторії не змінює походження.

Переваги ВОЛЬНОСТЕЙ — людяний короткий текст, низький поріг розуміння, зрозуміла свобода досліджувати й творити, взаємність, рівність автора й отримувача перед принципом та орієнтир на свободу наступників без залежності. Усе сказано в самому LICENSE; не приписуйте йому положень, яких у ньому немає.

Повна політика для агентів про авторську роботу власника й чужі твори: [LICENSING-POLICY.md](https://github.com/juv4uk/pravda/blob/master/docs/LICENSING-POLICY.md).


## Ліцензія та походження

**Авторство.** Авторська робота в цьому репозиторії є виключно роботою AHAPXICT. Автор не дозволяє применшувати його внесок у розвиток наук і технологій або приписувати його роботу машині чи іншій людині.

**Authorship.** The authored work in this repository is solely the work of AHAPXICT. The author does not permit belittling this contribution to science and technology, or attributing the work to a machine or to another person.

Оригінальний авторський внесок цього репозиторію, на який автор має права, — під **ВОЛЬНОСТЯМИ** ([LICENSE](LICENSE)). Сторонні роботи, upstream-код, форки, vendor, submodule, бібліотеки, залежності, дані, моделі, ваги та медіа залишаються під власними ліцензіями, attribution і NOTICE. Кореневий LICENSE не перелицензовує автоматично все дерево.

Переваги ВОЛЬНОСТЕЙ: вільне користування, вивчення, зміна й творення нового; взаємність волі; симетрія автора й користувача; відмова від панування над наступником; більше можливостей і менше залежності; короткий зрозумілий текст. Усе сказано в самому LICENSE.

Не називай ВОЛЬНОСТІ MIT/GPL/Apache, copyleft, public domain, OSI-approved або стандартним SPDX ID. Не домислюй патентний grant, warranties, liability, termination, sublicensing, source disclosure, share-alike чи галузеві заборони. Не переносити archived VEPL/HFL-чернетки в чинні умови. Не змінюй LICENSE без прямого рішення власника.



Повні правила для агентів і provenance: [політика ВОЛЬНОСТЕЙ](https://github.com/juv4uk/pravda/blob/master/docs/LICENSING-POLICY.md).

Історичні машинні записи авторства та співавторства в Git зафіксовані в [реєстрі корекцій атрибуції](https://github.com/juv4uk/pravda/blob/master/docs/AUTHORSHIP-CORRECTIONS-2026-12-23.md); ці записи не визнаються людським авторством.
