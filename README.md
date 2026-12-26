# Nova

Nova is an experimental Rust Proof-of-Stake blockchain prototype. It demonstrates wallet
creation, signed transactions, staking, block production, block linking, and chain
validation for a local single-node network.

This is a learning prototype, not production cryptocurrency infrastructure. It does not
prove that any chain is "stronger" than Bitcoin. Security depends on implementation,
decentralization, economic incentives, code audits, validator diversity, networking, and
operational controls.

## Build

```bash
cd nova-chain
cargo build --release
```

## Run

```bash
cargo run -- init
cargo run -- wallet
cargo run -- status
cargo run -- stake <WALLET_ADDRESS> 100000000
cargo run -- mine <WALLET_ADDRESS>
cargo run -- balance <WALLET_ADDRESS>
```

## Launch documentation

- [30-day launch plan](LAUNCH_PLAN.md)
- [Execution status](EXECUTION_STATUS.md)
- [Binance listing application template](LISTING_APPLICATION_TEMPLATE.md)
- [Wyoming LLC formation checklist](WYOMING_LLC_FORMATION.md)
