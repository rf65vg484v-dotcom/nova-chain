use axum::{extract::State, routing::get, Json, Router};
use clap::{Parser, Subcommand};
use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use rand::rngs::OsRng;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::RwLock;

const TOTAL_SUPPLY: u128 = 21_000_000_000_000_000;
const BLOCK_REWARD: u128 = 5_000_000;
const MIN_STAKE: u128 = 100_000_000;

#[derive(Parser)]
#[command(name = "nova", about = "Nova L1 Proof-of-Stake prototype")]
struct Cli {
    #[arg(short, long, default_value = ".nova")]
    data_dir: PathBuf,
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Init,
    Wallet,
    Balance {
        address: String,
    },
    Stake {
        address: String,
        amount: u128,
    },
    Send {
        from: String,
        to: String,
        amount: u128,
    },
    Mine {
        validator: String,
    },
    Status,
    Serve {
        #[arg(default_value_t = 3030)]
        port: u16,
    },
    Sync {
        url: String,
    },
}

#[derive(Clone, Serialize, Deserialize)]
struct Transaction {
    sender: String,
    recipient: String,
    amount: u128,
    nonce: u64,
    kind: TxKind,
    signature: String,
}

#[derive(Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Debug)]
enum TxKind {
    Transfer,
    Stake,
    Reward,
}

#[derive(Clone, Serialize, Deserialize)]
struct Block {
    index: u64,
    previous_hash: String,
    validator: String,
    timestamp: u64,
    transactions: Vec<Transaction>,
    hash: String,
}

#[derive(Clone, Serialize, Deserialize)]
struct Chain {
    balances: HashMap<String, u128>,
    stakes: HashMap<String, u128>,
    nonces: HashMap<String, u64>,
    blocks: Vec<Block>,
}

impl Chain {
    fn new() -> Self {
        let previous_hash = "0".repeat(64);
        let genesis = block_hash(&0u64.to_be_bytes(), &previous_hash, "genesis", 0, &[]);
        let mut chain = Self {
            balances: HashMap::new(),
            stakes: HashMap::new(),
            nonces: HashMap::new(),
            blocks: Vec::new(),
        };
        chain.blocks.push(Block {
            index: 0,
            previous_hash: "0".repeat(64),
            validator: "genesis".into(),
            timestamp: 0,
            transactions: Vec::new(),
            hash: genesis,
        });
        chain
    }

    fn tip_hash(&self) -> &str {
        &self.blocks.last().unwrap().hash
    }

    fn apply_transaction(&mut self, tx: &Transaction) -> Result<(), String> {
        if tx.kind == TxKind::Reward {
            let balance = self.balances.entry(tx.recipient.clone()).or_insert(0);
            *balance = balance.checked_add(tx.amount).ok_or("balance overflow")?;
            return Ok(());
        }

        let sender_balance = self.balances.get(&tx.sender).copied().unwrap_or(0);
        if sender_balance < tx.amount {
            return Err("insufficient balance".into());
        }
        let expected_nonce = self.nonces.get(&tx.sender).copied().unwrap_or(0);
        if tx.nonce != expected_nonce {
            return Err("invalid nonce".into());
        }

        match tx.kind {
            TxKind::Transfer => {
                if tx.sender != tx.recipient {
                    let sender = self.balances.get_mut(&tx.sender).unwrap();
                    *sender -= tx.amount;
                    let recipient = self.balances.entry(tx.recipient.clone()).or_insert(0);
                    *recipient = recipient.checked_add(tx.amount).ok_or("balance overflow")?;
                }
            }
            TxKind::Stake => {
                let sender = self.balances.get_mut(&tx.sender).unwrap();
                *sender -= tx.amount;
                *self.stakes.entry(tx.sender.clone()).or_insert(0) += tx.amount;
            }
            TxKind::Reward => unreachable!(),
        }
        *self.nonces.entry(tx.sender.clone()).or_insert(0) += 1;
        Ok(())
    }

    fn validate(&self) -> Result<(), String> {
        if self.blocks.is_empty() {
            return Err("missing genesis block".into());
        }
        let genesis = &self.blocks[0];
        let expected_genesis_hash =
            block_hash(&0u64.to_be_bytes(), &"0".repeat(64), "genesis", 0, &[]);
        if genesis.index != 0
            || genesis.previous_hash != "0".repeat(64)
            || genesis.validator != "genesis"
            || genesis.timestamp != 0
            || !genesis.transactions.is_empty()
            || genesis.hash != expected_genesis_hash
        {
            return Err("invalid genesis block".into());
        }

        for (height, block) in self.blocks.iter().enumerate().skip(1) {
            let previous = &self.blocks[height - 1];
            if block.index != height as u64 {
                return Err("invalid block height".into());
            }
            if block.previous_hash != previous.hash {
                return Err("broken block link".into());
            }
            let expected_hash = block_hash(
                &block.index.to_be_bytes(),
                &block.previous_hash,
                &block.validator,
                block.timestamp,
                &block.transactions,
            );
            if block.hash != expected_hash {
                return Err("invalid block hash".into());
            }
            if decode_hex(&block.validator)
                .and_then(|bytes| {
                    let public_key: [u8; 32] =
                        bytes.try_into().map_err(|_| "invalid validator address")?;
                    VerifyingKey::from_bytes(&public_key)
                        .map_err(|_| "invalid validator public key")?;
                    Ok(())
                })
                .is_err()
            {
                return Err("invalid validator address".into());
            }
            if block.transactions.len() != 1 {
                return Err("invalid block transaction count".into());
            }
            let reward = &block.transactions[0];
            if reward.kind != TxKind::Reward
                || reward.sender != "system"
                || reward.recipient != block.validator
                || reward.amount != BLOCK_REWARD
                || reward.nonce != 0
                || !reward.signature.is_empty()
            {
                return Err("invalid block reward".into());
            }
        }
        Ok(())
    }
}

fn hex(bytes: impl AsRef<[u8]>) -> String {
    bytes.as_ref().iter().map(|b| format!("{b:02x}")).collect()
}

fn address(key: &VerifyingKey) -> String {
    hex(key.as_bytes())
}

fn block_hash(
    index: &[u8],
    previous: &str,
    validator: &str,
    timestamp: u64,
    transactions: &[Transaction],
) -> String {
    let mut hasher = Sha256::new();
    hasher.update(index);
    hasher.update(previous.as_bytes());
    hasher.update(validator.as_bytes());
    hasher.update(timestamp.to_be_bytes());
    hasher.update(serde_json::to_vec(transactions).unwrap());
    hex(hasher.finalize())
}

fn load_chain(dir: &PathBuf) -> Chain {
    let path = dir.join("chain.json");
    if path.exists() {
        serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
    } else {
        Chain::new()
    }
}

fn save_chain(dir: &PathBuf, chain: &Chain) {
    fs::create_dir_all(dir).unwrap();
    fs::write(
        dir.join("chain.json"),
        serde_json::to_vec_pretty(chain).unwrap(),
    )
    .unwrap();
}

fn save_key(dir: &PathBuf, name: &str, signing_key: &SigningKey) {
    fs::create_dir_all(dir).unwrap();
    fs::write(dir.join(format!("{name}.key")), signing_key.to_bytes()).unwrap();
}

fn load_key(dir: &PathBuf, name: &str) -> SigningKey {
    let bytes = fs::read(dir.join(format!("{name}.key")))
        .unwrap_or_else(|_| panic!("wallet {name} not found; run `nova wallet`"));
    SigningKey::from_bytes(bytes.as_slice().try_into().unwrap())
}

fn sign_transaction(signing_key: &SigningKey, tx: &mut Transaction) {
    let unsigned = format!(
        "{}{}{}{}{:?}",
        tx.sender, tx.recipient, tx.amount, tx.nonce, tx.kind
    );
    let signature: Signature = signing_key.sign(unsigned.as_bytes());
    tx.signature = hex(signature.to_bytes());
}

fn decode_hex(value: &str) -> Result<Vec<u8>, String> {
    if value.len() % 2 != 0 {
        return Err("invalid hex".into());
    }
    let mut bytes = Vec::with_capacity(value.len() / 2);
    for pair in value.as_bytes().chunks_exact(2) {
        let hi = (pair[0] as char).to_digit(16).ok_or("invalid hex")?;
        let lo = (pair[1] as char).to_digit(16).ok_or("invalid hex")?;
        bytes.push(((hi << 4) | lo) as u8);
    }
    Ok(bytes)
}

fn verify_transaction(tx: &Transaction) -> Result<(), String> {
    if tx.signature.is_empty() {
        return Err("missing signature".into());
    }
    let public_bytes: [u8; 32] = decode_hex(&tx.sender)?
        .try_into()
        .map_err(|_| "invalid address")?;
    let public_key = VerifyingKey::from_bytes(&public_bytes).map_err(|_| "invalid public key")?;
    let signature_bytes: [u8; 64] = decode_hex(&tx.signature)?
        .try_into()
        .map_err(|_| "invalid signature")?;
    let signature = Signature::from_bytes(&signature_bytes);
    let unsigned = format!(
        "{}{}{}{}{:?}",
        tx.sender, tx.recipient, tx.amount, tx.nonce, tx.kind
    );
    public_key
        .verify(unsigned.as_bytes(), &signature)
        .map_err(|_| "invalid signature".into())
}

async fn chain_handler(State(state): State<Arc<RwLock<Chain>>>) -> Json<Chain> {
    let chain = (*state.read().await).clone();
    Json(chain)
}

async fn status_handler(State(state): State<Arc<RwLock<Chain>>>) -> Json<serde_json::Value> {
    let chain = state.read().await;
    Json(serde_json::json!({
        "height": chain.blocks.len().saturating_sub(1),
        "tip": chain.tip_hash(),
        "validators": chain.stakes.len()
    }))
}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();
    match cli.command {
        Commands::Init => {
            fs::create_dir_all(&cli.data_dir).unwrap();
            save_chain(&cli.data_dir, &Chain::new());
            println!("Nova chain initialized with supply {TOTAL_SUPPLY} NOVA base units");
        }
        Commands::Wallet => {
            let signing_key = SigningKey::generate(&mut OsRng);
            let addr = address(&signing_key.verifying_key());
            save_key(&cli.data_dir, &addr, &signing_key);
            let mut chain = load_chain(&cli.data_dir);
            chain.balances.entry(addr.clone()).or_insert(1_000_000_000);
            save_chain(&cli.data_dir, &chain);
            println!("wallet: {addr}");
        }
        Commands::Balance { address } => {
            let chain = load_chain(&cli.data_dir);
            println!("{}", chain.balances.get(&address).copied().unwrap_or(0));
        }
        Commands::Stake { address, amount } => {
            if amount < MIN_STAKE {
                panic!("minimum stake is {MIN_STAKE}");
            }
            let mut chain = load_chain(&cli.data_dir);
            let key = load_key(&cli.data_dir, &address);
            let mut tx = Transaction {
                sender: address,
                recipient: String::new(),
                amount,
                nonce: 0,
                kind: TxKind::Stake,
                signature: String::new(),
            };
            tx.nonce = chain.nonces.get(&tx.sender).copied().unwrap_or(0);
            sign_transaction(&key, &mut tx);
            if let Err(error) = verify_transaction(&tx) {
                panic!("{error}");
            }
            if let Err(error) = chain.apply_transaction(&tx) {
                panic!("{error}");
            }
            save_chain(&cli.data_dir, &chain);
            println!("staked {amount}");
        }
        Commands::Send { from, to, amount } => {
            let mut chain = load_chain(&cli.data_dir);
            let key = load_key(&cli.data_dir, &from);
            let mut tx = Transaction {
                sender: from,
                recipient: to,
                amount,
                nonce: 0,
                kind: TxKind::Transfer,
                signature: String::new(),
            };
            tx.nonce = chain.nonces.get(&tx.sender).copied().unwrap_or(0);
            sign_transaction(&key, &mut tx);
            if let Err(error) = verify_transaction(&tx) {
                panic!("{error}");
            }
            if let Err(error) = chain.apply_transaction(&tx) {
                panic!("{error}");
            }
            save_chain(&cli.data_dir, &chain);
            println!("sent {amount}");
        }
        Commands::Mine { validator } => {
            let mut chain = load_chain(&cli.data_dir);
            let stake = chain.stakes.get(&validator).copied().unwrap_or(0);
            if stake < MIN_STAKE {
                panic!("validator must have at least {MIN_STAKE} staked");
            }
            let previous = chain.tip_hash().to_string();
            let index = chain.blocks.len() as u64;
            let timestamp = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs();
            let reward = Transaction {
                sender: "system".into(),
                recipient: validator.clone(),
                amount: BLOCK_REWARD,
                nonce: 0,
                kind: TxKind::Reward,
                signature: String::new(),
            };
            let transactions = vec![reward];
            let hash = block_hash(
                &index.to_be_bytes(),
                &previous,
                &validator,
                timestamp,
                &transactions,
            );
            let block = Block {
                index,
                previous_hash: previous,
                validator,
                timestamp,
                transactions: transactions.clone(),
                hash,
            };
            for tx in &transactions {
                chain.apply_transaction(tx).unwrap();
            }
            chain.blocks.push(block);
            chain.validate().unwrap();
            save_chain(&cli.data_dir, &chain);
            println!("new block {} reward {}", index, BLOCK_REWARD);
        }
        Commands::Status => {
            let chain = load_chain(&cli.data_dir);
            println!(
                "height={} validators={} tip={}",
                chain.blocks.len() - 1,
                chain.stakes.len(),
                chain.tip_hash()
            );
        }
        Commands::Serve { port } => {
            let chain = Arc::new(RwLock::new(load_chain(&cli.data_dir)));
            let app = Router::new()
                .route("/chain", get(chain_handler))
                .route("/status", get(status_handler))
                .with_state(chain);
            let listener = tokio::net::TcpListener::bind(("127.0.0.1", port))
                .await
                .unwrap();
            println!("Nova node listening on http://127.0.0.1:{port}");
            axum::serve(listener, app).await.unwrap();
        }
        Commands::Sync { url } => {
            let endpoint = format!("{}/chain", url.trim_end_matches('/'));
            let candidate: Chain = reqwest::get(endpoint)
                .await
                .unwrap()
                .error_for_status()
                .unwrap()
                .json()
                .await
                .unwrap();
            candidate.validate().unwrap();
            let mut local = load_chain(&cli.data_dir);
            if candidate.blocks.len() > local.blocks.len() {
                candidate.validate().unwrap();
                local = candidate;
                save_chain(&cli.data_dir, &local);
                println!("synced height {}", local.blocks.len() - 1);
            } else {
                println!("local chain is equal or ahead");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn append_test_reward(chain: &mut Chain, amount: u128) {
        let signing_key = SigningKey::from_bytes(&[7; 32]);
        let validator = address(&signing_key.verifying_key());
        let index = chain.blocks.len() as u64;
        let previous_hash = chain.tip_hash().to_string();
        let reward = Transaction {
            sender: "system".into(),
            recipient: validator.clone(),
            amount,
            nonce: 0,
            kind: TxKind::Reward,
            signature: String::new(),
        };
        let transactions = vec![reward];
        let hash = block_hash(
            &index.to_be_bytes(),
            &previous_hash,
            &validator,
            1,
            &transactions,
        );
        chain.blocks.push(Block {
            index,
            previous_hash,
            validator,
            timestamp: 1,
            transactions,
            hash,
        });
    }

    #[test]
    fn genesis_is_valid() {
        let chain = Chain::new();
        assert_eq!(chain.blocks.len(), 1);
        assert_eq!(chain.blocks[0].index, 0);
        assert!(chain.validate().is_ok());
    }

    #[test]
    fn transfer_updates_balances_and_nonce() {
        let mut chain = Chain::new();
        chain.balances.insert("alice".into(), 1_000);

        let tx = Transaction {
            sender: "alice".into(),
            recipient: "bob".into(),
            amount: 250,
            nonce: 0,
            kind: TxKind::Transfer,
            signature: "test".into(),
        };

        assert!(chain.apply_transaction(&tx).is_ok());
        assert_eq!(chain.balances["alice"], 750);
        assert_eq!(chain.balances["bob"], 250);
        assert_eq!(chain.nonces["alice"], 1);
    }

    #[test]
    fn transfer_rejects_insufficient_balance_and_wrong_nonce() {
        let mut chain = Chain::new();
        chain.balances.insert("alice".into(), 100);

        let tx = Transaction {
            sender: "alice".into(),
            recipient: "bob".into(),
            amount: 101,
            nonce: 0,
            kind: TxKind::Transfer,
            signature: "test".into(),
        };
        assert_eq!(
            chain.apply_transaction(&tx),
            Err("insufficient balance".into())
        );

        let mut tx = tx;
        tx.amount = 10;
        tx.nonce = 7;
        assert_eq!(chain.apply_transaction(&tx), Err("invalid nonce".into()));
    }

    #[test]
    fn staking_moves_balance_and_registers_validator() {
        let mut chain = Chain::new();
        chain.balances.insert("validator".into(), 1_000_000_000);
        let tx = Transaction {
            sender: "validator".into(),
            recipient: String::new(),
            amount: 100_000_000,
            nonce: 0,
            kind: TxKind::Stake,
            signature: "test".into(),
        };

        assert!(chain.apply_transaction(&tx).is_ok());
        assert_eq!(chain.balances["validator"], 900_000_000);
        assert_eq!(chain.stakes["validator"], 100_000_000);
    }

    #[test]
    fn block_link_must_be_contiguous() {
        let mut chain = Chain::new();
        chain.blocks.push(Block {
            index: 2,
            previous_hash: chain.tip_hash().to_string(),
            timestamp: 1,
            validator: "validator".into(),
            transactions: Vec::new(),
            hash: "next".into(),
        });
        assert_eq!(chain.validate(), Err("invalid block height".into()));
    }

    #[test]
    fn rejects_tampered_block_hash() {
        let mut chain = Chain::new();
        append_test_reward(&mut chain, BLOCK_REWARD);
        chain.blocks[1].timestamp += 1;
        assert_eq!(chain.validate(), Err("invalid block hash".into()));
    }

    #[test]
    fn rejects_invalid_reward_even_when_hash_matches() {
        let mut chain = Chain::new();
        append_test_reward(&mut chain, BLOCK_REWARD + 1);
        assert_eq!(chain.validate(), Err("invalid block reward".into()));
    }

    #[test]
    fn rejects_altered_genesis() {
        let mut chain = Chain::new();
        chain.blocks[0].validator = "attacker".into();
        assert_eq!(chain.validate(), Err("invalid genesis block".into()));
    }
}
