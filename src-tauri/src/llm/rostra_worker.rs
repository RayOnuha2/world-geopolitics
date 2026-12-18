//! Single-model Rostra post & reply scheduler.
//!
//! Uses ONE tiny quantized GGUF model (LoRA fine-tuned via `training/`) with a
//! compact character-card prompt so 195+ countries can post & reply asynchronously
//! without keeping multiple models in RAM. No voice/TTS/STT.
//!
//! Falls back cleanly to deterministic geopolitical templates when no GGUF file
//! is present or when Low-RAM mode disables the LLM worker.

use serde::{Deserialize, Serialize};
use std::path::Path;
use crate::sim::diplomacy_ai::{Country, TurnEvent, WorldState};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RostraPost {
    pub id: u64,
    pub turn: u32,
    pub author_code: String,
    pub author_handle: String,
    pub reply_to_id: Option<u64>,
    pub body: String,
    pub sentiment: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CharacterCard {
    pub country: String,
    pub regime: String,
    pub mood: String,
    pub headline: String,
    pub concern: String,
    pub reply_to: Option<String>,
}

/// Build the ultra-compact character card fed to the fine-tuned Rostra GGUF model.
pub fn build_character_card(country: &Country, event: &TurnEvent, reply_to: Option<&str>) -> CharacterCard {
    let mood = if country.internal.unrest > 55.0 {
        "tense"
    } else if country.economy.growth_pct > 3.5 {
        "confident"
    } else if country.economy.inflation_pct > 7.5 {
        "anxious"
    } else {
        "measured"
    };
    let concern = if country.economy.inflation_pct > 7.0 {
        "rising inflation and fuel prices"
    } else if country.internal.unrest > 45.0 {
        "street protests and social unrest"
    } else {
        "trade security and strategic growth"
    };
    CharacterCard {
        country: country.name.clone(),
        regime: country.internal.regime.clone(),
        mood: mood.into(),
        headline: event.headline.clone(),
        concern: concern.into(),
        reply_to: reply_to.map(|s| s.to_string()),
    }
}

/// Format a character card into the exact prompt format used by `training/train_rostra_lora.py`.
pub fn format_rostra_prompt(card: &CharacterCard) -> String {
    match &card.reply_to {
        Some(parent) => format!(
            "COUNTRY: {} | REGIME: {} | MOOD: {} | CONCERN: {}\nEVENT: {}\nREPLY_TO: {}\nPOST:",
            card.country, card.regime, card.mood, card.concern, card.headline, parent
        ),
        None => format!(
            "COUNTRY: {} | REGIME: {} | MOOD: {} | CONCERN: {}\nEVENT: {}\nPOST:",
            card.country, card.regime, card.mood, card.concern, card.headline
        ),
    }
}

pub fn has_bundled_model(model_path: &Path) -> bool {
    model_path.exists() && model_path.extension().and_then(|s| s.to_str()) == Some("gguf")
}

/// Generate up to 3 spotlight Rostra posts and 1 reply for the turn.
/// When a bundled fine-tuned GGUF is wired in, the worker dispatches `format_rostra_prompt`
/// asynchronously via `llama.cpp` with `mmap` and auto-unloads after idle timeout.
pub fn generate_turn_posts(world: &WorldState, events: &[TurnEvent], next_id: &mut u64) -> Vec<RostraPost> {
    let mut posts = Vec::new();
    let max_events = events.len().min(3);

    for ev in events.iter().take(max_events) {
        let Some(country) = world.countries.iter().find(|c| c.code == ev.country_code) else {
            continue;
        };
        let card = build_character_card(country, ev, None);
        let id = *next_id;
        *next_id += 1;

        let body = format!(
            "{} — citizens watch closely as {} affects {}.",
            ev.headline, card.concern, country.name
        );

        posts.push(RostraPost {
            id,
            turn: world.turn,
            author_code: country.code.clone(),
            author_handle: format!("@{}News", country.code),
            reply_to_id: None,
            body,
            sentiment: card.mood,
        });
    }

    // Add 1 rival reaction reply when at least one post exists.
    if let Some(first) = posts.first().cloned() {
        if let Some(rival_rel) = world.relations.iter().find(|r| {
            r.score < -15.0
                && (world.countries[r.a_id].code == first.author_code
                    || world.countries[r.b_id].code == first.author_code)
        }) {
            let rival = if world.countries[rival_rel.a_id].code == first.author_code {
                &world.countries[rival_rel.b_id]
            } else {
                &world.countries[rival_rel.a_id]
            };
            let reply_id = *next_id;
            *next_id += 1;
            posts.push(RostraPost {
                id: reply_id,
                turn: world.turn,
                author_code: rival.code.clone(),
                author_handle: format!("@{}MFA", rival.code),
                reply_to_id: Some(first.id),
                body: format!(
                    "Markets and ministries in {} are monitoring developments following {}.",
                    rival.name, first.author_code
                ),
                sentiment: "measured".into(),
            });
        }
    }

    posts
}
