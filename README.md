<p align="center">
  <img src="https://img.shields.io/badge/Language-Rust-orange?logo=rust" />
  <img src="https://img.shields.io/badge/Language-Python-blue?logo=python" />
  <img src="https://img.shields.io/badge/Scripting-Bash-lightgrey?logo=gnubash" />
  <img src="https://img.shields.io/badge/Open%20Source-Yes-brightgreen?logo=opensourceinitiative" />
</p>

<h1 align="center">AJENTIC</h1>

AJENTIC is a new kind of platform for working with AI — one built for **trust, control, and reliability**.

Most AI tools act like black boxes: they guess, they improvise, and they behave differently from one moment to the next.  
AJENTIC takes the opposite approach. It gives AI a **clear set of rules**, a **safe workspace**, and a **transparent record of everything it does**, so teams can rely on it for real work, not just experiments.

At its core, AJENTIC provides a **controlled, deterministic, and auditable interface** between a language model and the environment it operates in.  
That means every action is governed, every change is traceable, and every result can be reproduced.

---

## 🌟 What AJENTIC Helps You Do

- **Work with AI confidently** — knowing every step is checked, validated, and recorded  
- **Keep AI inside safe boundaries** — no surprises, no hidden actions  
- **Build long-running workflows** — where consistency matters as much as intelligence  
- **Understand exactly what happened** — thanks to a complete, typed execution history  
- **Use AI as a partner, not a wildcard** — AJENTIC keeps the system stable while the model focuses on reasoning  

It’s AI with guardrails — not to limit creativity, but to make outcomes dependable.

---

## 🧩 How AJENTIC Works (High-Level)

AJENTIC separates responsibilities so the system stays predictable:

- **The planner (AI)** suggests one action at a time  
- **The harness** decides what’s allowed and updates the system  
- **The executor** performs the mechanical work  
- **The ledger** records every successful step  
- **Replay** can rebuild the entire process exactly  

This structure keeps AI powerful but grounded — a collaborator, not a loose cannon.

---

## 🚧 Where the Project Is Today

AJENTIC is being built in **phases**, each adding one carefully-scoped capability:

- defining the system’s contracts  
- establishing canonical state  
- enforcing deterministic execution  
- recording typed, append-only history  

Future phases will introduce:

- persistence  
- policy hardening  
- replay export  
- external interfaces  
- multi-tier planner escalation  

The goal is simple: **grow the system without ever compromising reliability.**

---

## 📁 Repository Structure

```
ajentic/
  README.md
  docs/
  schemas/
  policies/
  core/
  tests/
  .github/
```

- **docs/** — architecture, governance rules, and phase definitions  
- **schemas/** — the contract surfaces AI must follow  
- **policies/** — what the system allows or rejects  
- **core/** — the deterministic engine that keeps everything stable  
- **tests/** — ensuring reproducibility and correctness  

---

## 🧭 Our Guiding Principle

**Do the smallest correct thing.  
Stop when the phase is complete.  
Advance only when the system is stable.**

AJENTIC is built for teams who want AI they can trust — not just AI that feels impressive in the moment.
