# Nova Production Launch Gate

## Status

**Mainnet launch is blocked.** The current implementation is an experimental
single-node prototype. It is not approved for custody, public value transfer,
validator incentives, or production settlement.

## Required before mainnet

1. Replace the JSON-file ledger with durable, replayable state and atomic persistence.
2. Add peer discovery, authenticated networking, mempool validation, finality, and fork
   resolution.
3. Replay every historical block and transaction in a deterministic state machine.
4. Implement public-validator selection, slashing, penalties, and stake accounting.
5. Complete independent protocol, cryptography, wallet, network, and dependency audits.
6. Operate a public testnet with diverse validators and adversarial testing.
7. Publish genesis parameters, supply policy, reward schedule, release hashes, and
   upgrade procedures.
8. Establish key custody, treasury controls, incident response, backups, and monitoring.
9. Complete legal, tax, regulatory, sanctions, and consumer-protection review.
10. Obtain the infrastructure, domain, validator, and signing approvals required for a
    real public network.

## Explicitly prohibited until these gates pass

- Advertising NOVA as a production currency or store of value.
- Claiming a public validator set or mainnet consensus.
- Listing or selling NOVA on an exchange.
- Custody of real user funds.
- Reusing the prototype genesis or supply in a production network.

## Safe next deployment

The next safe step is a public testnet with no real monetary value, documented reset
procedures, and a named testnet operator. Mainnet requires a separate signed genesis
and independent readiness approval.
