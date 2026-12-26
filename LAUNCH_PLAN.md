# Nova 30-Day Launch Plan

## Purpose

This plan launches an MVP test network and public information surfaces. It does not
authorize a public token sale, exchange listing, investment claim, or mainnet launch.

## Week 1: Product and protocol

- Replace the JSON prototype with a replay-safe ledger and authenticated transaction model.
- Add transaction, block, and state validation tests.
- Define genesis supply, reward schedule, fees, slashing, and validator lifecycle.
- Establish a reproducible build and vulnerability-reporting policy.

## Week 2: Digital surfaces

- Publish the PWA at a controlled test domain.
- Prepare iOS and Android wrappers only after the web wallet is stable.
- Add desktop packaging for Linux, macOS, and Windows.
- Publish API status, explorer, faucet policy, and technical documentation.

## Week 3: Security and operations

- Run adversarial test cases and load tests.
- Use independent protocol, wallet, dependency, and penetration reviews.
- Separate release, signing, domain, DNS, and social-media credentials.
- Record a release checklist and incident-response runbook.

## Week 4: Closed testnet

- Invite validators through a documented allowlist.
- Publish a bug-bounty scope and responsible-disclosure address.
- Verify backups, upgrades, chain reset procedure, and monitoring.
- Produce a signed readiness report before any public mainnet decision.

## Platform requirements

| Platform | Initial action | Release gate |
|---|---|---|
| Web/PWA | Static website and installable wallet UI | HTTPS, CSP, signed releases, tested offline behavior |
| Android | TWA or native wrapper | Google Play review, Play Integrity, key custody |
| iOS | Native or TWA-equivalent wrapper | Apple Developer review, secure enclave use |
| Windows/macOS/Linux | Signed desktop packages | OS signing/notarization and updater verification |
| GitHub | Source, releases, provenance, security policy | Branch protection and release attestations |
| X/Telegram/Discord | Official announcements and support | MFA, role separation, anti-impersonation notices |

## Listings

Exchange listings, wallet listings, data aggregators, and app stores require real
technical maturity and organizational approvals. Before applying:

- maintain a public source repository and reproducible release;
- publish network specifications and supply accounting;
- obtain security and legal reviews in the operating jurisdictions;
- disclose team, treasury, custody, and governance roles;
- provide a responsible disclosure channel and incident policy;
- do not purchase volume, fake listings, or engagement.

## Binance/BSC readiness gate

An exchange listing is separate from deploying a BEP-20/BSC contract.

1. Confirm that the project uses a BSC-compatible BEP-20 asset, or obtain a review
   showing why an independent Nova L1 should be listed instead.
2. Engage an independent token-contract auditor and publish the exact source,
   chain ID, contract address, compiler, and bytecode.
3. Complete a legal review of token status, issuer entity, sanctions controls,
   marketing claims, securities risk, and jurisdiction restrictions.
4. Build verifiable supply, custody, treasury, vesting, and burn accounting.
5. Complete testnet deployment and public validator/integration testing.
6. Submit only through the user's authorized Binance listing channels and provide
   the operational, security, and compliance evidence requested there.
7. Do not represent a listing application or listing process as approved before
   Binance gives written confirmation.

## Required launch identities

The owner must provide only through approved account-creation workflows:

- a domain name;
- legal entity or jurisdiction;
- support and security email addresses;
- Apple, Google, Microsoft, and GitHub organization identities;
- a named compliance/security reviewer;
- production infrastructure budget.
