//! Real-world social strata (pops) + EU4/EU5 institutional estates.
//!
//! Drives emergent protests, strikes, regional separatism, military coups,
//! and revolutions without scripted event chains.

use serde::{Deserialize, Serialize};
use crate::sim::goods::{EconomyState, Good};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SocialGroup {
    pub key: String,
    pub label: String,
    /// Percentage share of population (all groups in a country sum to ~100.0).
    pub share_pct: f32,
    /// 0..=100 wealth / standard of living.
    pub wealth: f32,
    /// 0..=100 current happiness.
    pub happiness: f32,
    /// 0..=100 political clout.
    pub clout: f32,
    /// 0..=100 grievance / militancy.
    pub militancy: f32,
    /// True if concentrated in a specific region (can trigger separatism).
    pub regional: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EstateKind {
    Military,
    Business,
    Bureaucracy,
    Traditional,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Estate {
    pub kind: EstateKind,
    pub influence: f32,
    pub loyalty: f32,
    pub privileges: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CrisisKind {
    None,
    StrikeWave,
    MassProtests,
    SeparatistUnrest,
    CoupRisk,
    Revolution,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InternalState {
    pub regime: String,
    pub stability: f32,
    pub legitimacy: f32,
    pub corruption: f32,
    pub unrest: f32,
    pub war_weariness: f32,
    pub pops: Vec<SocialGroup>,
    pub estates: [Estate; 4],
    pub active_crisis: CrisisKind,
}

impl InternalState {
    /// Combined production & tax efficiency multiplier from stability and estates.
    pub fn efficiency_multiplier(&self) -> f32 {
        let stab_factor = 0.78 + (self.stability / 100.0) * 0.34;
        let biz_bonus = (self.estates[1].loyalty - 50.0) * 0.002;
        let crisis_pen = match self.active_crisis {
            CrisisKind::None => 0.0,
            CrisisKind::StrikeWave => -0.10,
            CrisisKind::MassProtests => -0.14,
            CrisisKind::SeparatistUnrest => -0.08,
            CrisisKind::CoupRisk => -0.18,
            CrisisKind::Revolution => -0.30,
        };
        (stab_factor + biz_bonus + crisis_pen).clamp(0.45, 1.30)
    }

    pub fn avg_happiness(&self) -> f32 {
        let mut total_w = 0.0f32;
        let mut acc = 0.0f32;
        for p in &self.pops {
            acc += p.happiness * p.share_pct;
            total_w += p.share_pct;
        }
        if total_w > 0.0 { acc / total_w } else { 50.0 }
    }

    /// Update pop happiness, militancy, estate loyalty, stability, and emergent crisis.
    pub fn tick_month(&mut self, econ: &EconomyState) {
        let food = econ.fulfillment_ratio(Good::Food);
        let energy = econ.fulfillment_ratio(Good::Electricity);
        let consumer = econ.fulfillment_ratio(Good::ConsumerGoods);
        let basics = food * 0.45 + consumer * 0.35 + energy * 0.20;
        let infl_pen = (econ.inflation_pct - 3.0).max(0.0) * 1.4;
        let war_pen = self.war_weariness * 0.35;

        let mut weighted_militancy = 0.0f32;
        let mut share_sum = 0.0f32;
        let mut regional_hot = false;

        for p in &mut self.pops {
            let wealth_cushion = (p.wealth / 100.0) * 14.0;
            let target_happy = (25.0 + basics * 62.0 + wealth_cushion - infl_pen - war_pen).clamp(5.0, 98.0);
            p.happiness = p.happiness * 0.8 + target_happy * 0.2;

            if p.happiness < 42.0 {
                p.militancy = (p.militancy + (42.0 - p.happiness) * 0.14).clamp(0.0, 100.0);
            } else {
                p.militancy = (p.militancy - 1.5).clamp(0.0, 100.0);
            }

            if p.regional && p.militancy > 65.0 {
                regional_hot = true;
            }
            weighted_militancy += p.militancy * p.share_pct;
            share_sum += p.share_pct;
        }

        let avg_mil = if share_sum > 0.0 { weighted_militancy / share_sum } else { 0.0 };
        self.unrest = (self.unrest * 0.7 + avg_mil * 0.3).clamp(0.0, 100.0);

        let target_stab = (85.0 - self.unrest * 0.75 - self.war_weariness * 0.25).clamp(0.0, 100.0);
        self.stability = self.stability * 0.85 + target_stab * 0.15;

        // Estate loyalty drifts softly toward equilibrium based on economy & privileges.
        for e in &mut self.estates {
            let priv_bonus = (e.privileges.len() as f32) * 5.0;
            let eq = match e.kind {
                EstateKind::Military => 52.0 + priv_bonus - self.war_weariness * 0.25,
                EstateKind::Business => 48.0 + priv_bonus + econ.growth_pct * 2.0 - econ.inflation_pct * 0.5,
                EstateKind::Bureaucracy => 50.0 + priv_bonus - self.corruption * 0.2,
                EstateKind::Traditional => 50.0 + priv_bonus + (self.stability - 50.0) * 0.25,
            };
            e.loyalty = (e.loyalty * 0.9 + eq.clamp(5.0, 98.0) * 0.1).clamp(0.0, 100.0);
        }

        let mil = &self.estates[0];
        self.active_crisis = if self.legitimacy < 22.0 && self.unrest > 70.0 {
            CrisisKind::Revolution
        } else if mil.influence > 55.0 && mil.loyalty < 32.0 && self.legitimacy < 45.0 {
            CrisisKind::CoupRisk
        } else if regional_hot {
            CrisisKind::SeparatistUnrest
        } else if self.unrest > 58.0 {
            CrisisKind::MassProtests
        } else if self.unrest > 40.0 {
            CrisisKind::StrikeWave
        } else {
            CrisisKind::None
        };
    }

    pub fn toggle_privilege(&mut self, kind: EstateKind, privilege: &str) -> bool {
        let idx = match kind {
            EstateKind::Military => 0,
            EstateKind::Business => 1,
            EstateKind::Bureaucracy => 2,
            EstateKind::Traditional => 3,
        };
        let e = &mut self.estates[idx];
        if let Some(pos) = e.privileges.iter().position(|p| p == privilege) {
            e.privileges.remove(pos);
            e.influence = (e.influence - 8.0).clamp(5.0, 95.0);
            e.loyalty = (e.loyalty - 6.0).clamp(0.0, 100.0);
            false
        } else {
            e.privileges.push(privilege.to_string());
            e.influence = (e.influence + 8.0).clamp(5.0, 95.0);
            e.loyalty = (e.loyalty + 6.0).clamp(0.0, 100.0);
            true
        }
    }
}

pub fn default_estates() -> [Estate; 4] {
    [
        Estate { kind: EstateKind::Military, influence: 40.0, loyalty: 62.0, privileges: vec![] },
        Estate { kind: EstateKind::Business, influence: 45.0, loyalty: 58.0, privileges: vec![] },
        Estate { kind: EstateKind::Bureaucracy, influence: 38.0, loyalty: 60.0, privileges: vec![] },
        Estate { kind: EstateKind::Traditional, influence: 35.0, loyalty: 57.0, privileges: vec![] },
    ]
}
