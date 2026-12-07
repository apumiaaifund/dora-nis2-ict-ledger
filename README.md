# dora-nis2-ict-ledger

[![M8ven Score](https://m8ven.io/badge/apumiaaifund/dora-nis2-ict-ledger)](https://m8ven.io/server/apumiaaifund/dora-nis2-ict-ledger)

**Zero-Float Rust 2021 (`#![forbid(unsafe_code)]`, 0 external dependencies) verification engine for EU DORA (Reg. 2022/2554) & NIS2 ICT Third-Party Risk and Incident Reporting SLAs.**

## Core Invariants
- **Incident SLA Audit (DORA Art. 19 / NIS2 Art. 23):** Exact integer-second verification across 4-hour initial notification (`14,400s`), 72-hour intermediate report (`259,200s`), and 30-day final report (`2,592,000s`).
- **ICT Concentration Risk (`i128` / `bps`):** Basis-point concentration verification (`10,000 bps = 100.00%`) for Register of Information (RoI) compliance with zero IEEE 754 floating-point drift.

## Live Ecosystem & Verification
- **Cryptographic Provenance & MCP Gateway:** `https://apumia.space`
- **Enterprise Trust & Procurement Center:** `https://apumiaaifund.github.io/trust/`
