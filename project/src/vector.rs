//! Vector memory. Notes and transcripts are cut into overlapping chunks, embedded through OpenRouter and kept in
//! knowledge/vectors.json. Notes generation searches it for related earlier material, so the model gets the few
//! relevant chunks instead of the whole history.
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::fs;
use std::path::Path;

pub const INDEX_FILE: &str = "knowledge/vectors.json";
/// Multilingual, 8k-token input, about $0.01 per million tokens on OpenRouter (checked 2026-10-20).
const EMBED_MODEL: &str = "baai/bge-m3";
const OPENROUTER: &str = "https://openrouter.ai/api/v1";
const CHUNK_CHARS: usize = 2000;
const OVERLAP_CHARS: usize = 200;
const BATCH: usize = 32;

#[derive(Serialize, Deserialize, Clone)]
pub struct Entry {
    pub source: String,
    pub text: String,
    pub vec: Vec<f32>,
}

#[derive(Serialize, Deserialize, Default)]
pub struct Index {
    pub entries: Vec<Entry>,
}

impl Index {
    pub fn load() -> Result<Index, String> {
        match fs::read_to_string(INDEX_FILE) {
            Ok(t) => serde_json::from_str(&t).map_err(|e| format!("{INDEX_FILE}: {e}")),
            Err(_) => Ok(Index::default()),
        }
    }

    fn save(&self) -> Result<(), String> {
        let body = serde_json::to_vec(self).map_err(|e| e.to_string())?;
        dsx::config::write_atomic(Path::new(INDEX_FILE), &body).map_err(|e| format!("{INDEX_FILE}: {e}"))
    }
}

/// Overlapping character windows, so a sentence cut at one edge still appears whole in the next chunk.
pub fn chunks(text: &str) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    let mut start = 0;
    while start < chars.len() {
        let end = (start + CHUNK_CHARS).min(chars.len());
        out.push(chars[start..end].iter().collect());
        if end == chars.len() {
            break;
        }
        start = end - OVERLAP_CHARS;
    }
    out
}

/// Embeddings are off: only DeepSeek and Jev are used, and neither offers embeddings. Notes are still saved; search
/// over past notes returns nothing until a local embedding model is added here.
fn embed(_key: &str, _inputs: &[String]) -> Result<Vec<Vec<f32>>, String> {
    Err("embeddings are off: no embedding model is configured".into())
}

/// Retry wrapper for `embed_once`, kept for when an embedding model is added back.
#[allow(dead_code)]
fn embed_retry(key: &str, inputs: &[String]) -> Result<Vec<Vec<f32>>, String> {
    let mut wait = 5;
    for attempt in 0..5 {
        match embed_once(key, inputs) {
            Err(e) if e.contains("429") && attempt < 4 => {
                std::thread::sleep(std::time::Duration::from_secs(wait));
                wait *= 2;
            }
            other => return other,
        }
    }
    Err("embeddings: retries exhausted".into())
}

fn embed_once(key: &str, inputs: &[String]) -> Result<Vec<Vec<f32>>, String> {
    let body = json!({ "model": EMBED_MODEL, "input": inputs });
    let reply: Value = ureq::post(&format!("{OPENROUTER}/embeddings"))
        .set("Authorization", &format!("Bearer {key}"))
        .send_json(body)
        .map_err(|e| format!("embeddings: {e}"))?
        .into_json()
        .map_err(|e| e.to_string())?;
    reply["data"]
        .as_array()
        .ok_or("embeddings reply has no data")?
        .iter()
        .map(|d| {
            d["embedding"]
                .as_array()
                .map(|a| a.iter().filter_map(|x| x.as_f64().map(|f| f as f32)).collect())
                .ok_or_else(|| "embedding missing".to_string())
        })
        .collect()
}

/// Re-index one file: its old chunks are dropped first, so editing a note and indexing it again never duplicates it.
pub fn index_file(key: &str, source: &Path) -> Result<usize, String> {
    let text = fs::read_to_string(source).map_err(|e| format!("{}: {e}", source.display()))?;
    let name = source.to_string_lossy().into_owned();
    let parts = chunks(&text);
    let mut vecs = Vec::with_capacity(parts.len());
    for batch in parts.chunks(BATCH) {
        vecs.extend(embed(key, batch)?);
    }
    let mut idx = Index::load()?;
    idx.entries.retain(|e| e.source != name);
    idx.entries.extend(parts.into_iter().zip(vecs).map(|(text, vec)| Entry { source: name.clone(), text, vec }));
    idx.save()?;
    Ok(idx.entries.iter().filter(|e| e.source == name).count())
}

/// The k chunks closest to `query` by cosine similarity, best first.
pub fn search(key: &str, query: &str, k: usize) -> Result<Vec<(f32, Entry)>, String> {
    let idx = Index::load()?;
    if idx.entries.is_empty() {
        return Ok(vec![]);
    }
    let q = embed(key, &[query.to_string()])?.pop().ok_or("no query embedding")?;
    let mut scored: Vec<(f32, Entry)> = idx.entries.into_iter().map(|e| (cosine(&q, &e.vec), e)).collect();
    scored.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    scored.truncate(k);
    Ok(scored)
}

fn cosine(a: &[f32], b: &[f32]) -> f32 {
    let dot: f32 = a.iter().zip(b).map(|(x, y)| x * y).sum();
    let na: f32 = a.iter().map(|x| x * x).sum::<f32>().sqrt();
    let nb: f32 = b.iter().map(|x| x * x).sum::<f32>().sqrt();
    if na == 0.0 || nb == 0.0 { 0.0 } else { dot / (na * nb) }
}
