# Quasar Vulnerability Proof of Concept (PoC)

This repository contains fully working automated tests simulating the Quasar critical framework vulnerabilities (QSR-01 and QSR-03) inside a standalone runtime.

## Requirements
- Rust & Cargo
- Solana CLI (`cargo build-sbf` enabled)

## Running the PoC

Since Quasar vulnerabilities occur natively within the Solana BPF architecture, you must first compile the exploit payload into an SBPF `.so` binary before running the Mollusk-SVM execution tests:

```bash
# 1. Compile the BPF payload
cargo build-sbf

# 2. Run the exploits against the SVM loader
cargo test
```

The test runner will deploy the target payload into a simulated Mollusk SVM environment. The tests actively assert that the framework triggers critical Access Violations (QSR-03) and OOB memory overruns (QSR-01) on execution.
