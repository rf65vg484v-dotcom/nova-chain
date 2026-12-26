use clap::{Parser, Subcommand};
use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use rand::rngs::OsRng;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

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

#[derive(Serialize, Deserialize)]
struct Chain {
    balances: HashMap<String, u128>,
    stakes: HashMap<String, u128>,
    nonces: HashMap<String, u64>,
    blocks: Vec<Block>,
}

impl Chain {
    fn new() -> Self {
        let genesis = block_hash(&0u64.to_be_bytes(), "", "", 0, &[]);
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
                let sender = self.balances.get_mut(&tx.sender).unwrap();
                *sender -= tx.amount;
                *self.balances.entry(tx.recipient.clone()).or_insert(0) =
                    self.balances[&tx.recipient].saturating_add(tx.amount);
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
        if self.blocks.is_empty() || self.blocks[0].index != 0 {
            return Err("missing genesis block".into());
        }
        for pair in self.blocks.windows(2) {
            if pair[1].index != pair[0].index + 1 {
                return Err("invalid block height".into());
            }
            if pair[1].previous_hash != pair[0].hash {
                return Err("broken block link".into());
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

fn main() {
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
    }
}
