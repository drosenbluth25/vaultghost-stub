// lib.rs
// CC0 – no copyright

use serde::{Serialize, Deserialize};
use sha2::{Sha256, Digest};
use std::time::{SystemTime, UNIX_EPOCH};

// ----------------------------------------------------------------------
// Core Data Structures
// ----------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionRecord {
    pub prompt_hash: String,
    pub response_hash: String,
    pub model_fingerprint: String,
    pub timestamp: u64,
    pub user_pubkey: String,
    pub provider_sig: String,
    #[serde(default)]
    pub anchor_merkle_proof: Vec<String>,
}

impl SessionRecord {
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap()
    }
    pub fn from_json(data: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(data)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SelectiveDisclosureProof {
    pub session_ids: Vec<String>,
    pub proof_data: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CoercionLock {
    pub user_pubkey: String,
    pub watchtower_pubkeys: Vec<String>,
    pub unlock_time: u64,
    pub deadman_switch: bool,
}

impl CoercionLock {
    pub fn is_unlocked(&self) -> bool {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        self.deadman_switch || now >= self.unlock_time
    }
}

// ----------------------------------------------------------------------
// Merkle Tree
// ----------------------------------------------------------------------

fn hash_pair(left: &str, right: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(hex::decode(left).unwrap());
    hasher.update(hex::decode(right).unwrap());
    hex::encode(hasher.finalize())
}

pub fn verify_merkle_proof(leaf: &str, proof: &[String], root: &str) -> bool {
    let mut current = leaf.to_string();
    for sibling in proof {
        current = hash_pair(&current, sibling);
    }
    current == *root
}

// ----------------------------------------------------------------------
// Hybrid Anchor (stub)
// ----------------------------------------------------------------------

pub struct HybridAnchor {
    pub user_anchor: Option<String>,
    pub consortium_root: Option<String>,
}

impl HybridAnchor {
    pub fn new() -> Self {
        Self { user_anchor: None, consortium_root: None }
    }
    pub fn anchor(&mut self, session: &SessionRecord) -> String {
        let h = Sha256::digest(session.to_json().as_bytes());
        let h_hex = hex::encode(h);
        self.user_anchor = Some(h_hex.clone());
        // simulate consortium anchor
        self.consortium_root = Some(hex::encode(Sha256::digest(h_hex.as_bytes())));
        self.consortium_root.clone().unwrap()
    }
}
