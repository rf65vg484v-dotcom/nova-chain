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

## Local multi-node sync

Terminal 1:

```bash
cargo run -- --data-dir /tmp/nova-node-a serve 3030
```

Terminal 2:

```bash
cargo run -- --data-dir /tmp/nova-node-b sync http://127.0.0.1:3030
cargo run -- --data-dir /tmp/nova-node-b status
```

## Docker

```bash
docker build -t nova-node:0.1.3 .
docker run --rm nova-node:0.1.3 --help
```

## Prototype limitations

The HTTP node and sync command are local test tools, not production networking or
consensus. Sync checks block links, hashes, and the prototype reward shape, but it does
not replay and independently verify the complete ledger state or establish consensus
among validators. Do not use this prototype to custody funds or represent it as a
production network.

## Launch documentation

- [Production launch gate](PRODUCTION_LAUNCH.md)
- [30-day launch plan](LAUNCH_PLAN.md)
- [Execution status](EXECUTION_STATUS.md)
- [Binance listing application template](LISTING_APPLICATION_TEMPLATE.md)
- [Wyoming LLC formation checklist](WYOMING_LLC_FORMATION.md)
- [Saudi sole proprietorship formation preparation](SAUDI_BUSINESS_FORMATION.md)
