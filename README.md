# Sovereign AI Workflows Lab

Interactive Pure-Rust/WASM **WebGPU + WebGL2** simulations and deterministic latency-budget CLI tools for three modern AI engineering workflows, built by [Pragmatic AI Labs (PAIML)](https://paiml.com).

- **Live Interactive Site:** [https://paiml.github.io/sovereign-ai-workflows-lab/](https://paiml.github.io/sovereign-ai-workflows-lab/)
- **Organization:** [https://github.com/paiml](https://github.com/paiml)

## Workflow Tracks

1. **Aprender CLI (`aprender-cli`)** — Inference & KV-cache throughput roofline (`Tokenize → PrefillMatmul → DecodeAttention`).
2. **Databricks Delta (`databricks-delta`)** — Lakehouse DAG & shuffle bottleneck (`BronzeIngest → SilverShuffle → GoldDeltaWrite`).
3. **Google Antigravity CLI (`antigravity-cli`)** — Multi-agent tool-calling & context budget (`ContextLoad → ParallelTools → VerifierGate`).

## Quick Start

```bash
# Run deterministic CLI budget evaluation
cargo run -p workflow-core -- aprender-cli 4 true
cargo run -p workflow-core -- databricks-delta 16 true
cargo run -p workflow-core -- antigravity-cli 4 true

# Verify 100% line coverage on workflow-core
cargo llvm-cov -p workflow-core --fail-under-lines 100

# Validate contracts and self-testing site gates
pv validate contracts/workflows-v1.yaml
bash scripts/verify-hygiene.sh --self-test
bash scripts/verify-seo.sh --self-test
```

## License

MIT — © Pragmatic AI Labs (PAIML)
