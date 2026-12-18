//! Deterministic utility-driven geopolitical AI & full monthly turn runner.
//! Zero API keys, zero network calls — instant turns.

use serde::{Deserialize, Serialize};
use crate::sim::goods::EconomyState;
use crate::sim::pops_estates::{CrisisKind, InternalState};
use crate::sim::trade::{clear_trade, Chokepoint, TradeRoute};
use crate::sim::war_tech::{MilitaryState, TechState};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Country {
    pub id: usize,
    pub code: String,
    pub name: String,
    pub population_m: f32,
    pub lon: f32,
    pub lat: f32,
    pub bloc: String,
    pub economy: EconomyState,
    pub internal: InternalState,
    pub military: MilitaryState,
    pub tech: TechState,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Relation {
    pub a_id: usize,
    pub b_id: usize,
    /// -100..=100
    pub score: f32,
    pub allied: bool,
    pub sanctioned: bool,
    pub at_war: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TurnEvent {
    pub turn: u32,
    pub country_code: String,
    pub category: String,
    pub headline: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorldState {
    pub turn: u32,
    pub year: u32,
    pub month: u32,
    pub player_country_id: usize,
    pub countries: Vec<Country>,
    pub routes: Vec<TradeRoute>,
    pub relations: Vec<Relation>,
    pub chokepoint_blockades: Vec<(Chokepoint, f32)>,
}

impl WorldState {
    pub fn is_at_war(&self, country_id: usize) -> bool {
        self.relations
            .iter()
            .any(|r| r.at_war && (r.a_id == country_id || r.b_id == country_id))
    }

    /// Advance the entire world by 1 month deterministically.
    pub fn advance_month(&mut self) -> Vec<TurnEvent> {
        self.turn += 1;
        self.month += 1;
        if self.month > 12 {
            self.month = 1;
            self.year += 1;
        }

        let mut events = Vec::new();
        let war_flags: Vec<bool> = (0..self.countries.len()).map(|id| self.is_at_war(id)).collect();

        // 1. Clear global trade flows first (including sanctions & chokepoint blockades).
        let mut economies: Vec<EconomyState> = self.countries.iter().map(|c| c.economy.clone()).collect();
        clear_trade(&mut self.routes, &mut economies, &self.chokepoint_blockades);
        for (c, e) in self.countries.iter_mut().zip(economies.into_iter()) {
            c.economy = e;
        }

        // 2. Tick economy, pops/estates, tech, and military readiness for each country.
        for (i, c) in self.countries.iter_mut().enumerate() {
            let at_war = war_flags[i];
            let demand = c.military.monthly_demand(at_war);
            let eff = c.internal.efficiency_multiplier() * c.tech.econ_multiplier();
            c.economy.tick_month(c.population_m, eff, &demand);
            c.military.tick_readiness(&c.economy);
            c.tech.tick_month(&c.economy);

            if at_war {
                c.internal.war_weariness = (c.internal.war_weariness + 2.2).clamp(0.0, 100.0);
            } else {
                c.internal.war_weariness = (c.internal.war_weariness - 1.2).clamp(0.0, 100.0);
            }

            let prev_crisis = c.internal.active_crisis;
            c.internal.tick_month(&c.economy);

            if c.internal.active_crisis != prev_crisis && c.internal.active_crisis != CrisisKind::None {
                events.push(TurnEvent {
                    turn: self.turn,
                    country_code: c.code.clone(),
                    category: "internal".into(),
                    headline: format!("{} faces {:?}", c.name, c.internal.active_crisis),
                });
            }
            if c.economy.inflation_pct > 10.0 && self.turn % 3 == 0 {
                events.push(TurnEvent {
                    turn: self.turn,
                    country_code: c.code.clone(),
                    category: "economy".into(),
                    headline: format!("Inflation surges to {:.1}% in {}", c.economy.inflation_pct, c.name),
                });
            }
        }

        // 3. Utility diplomacy check: resolve ongoing wars & sanction spillovers.
        for r in &mut self.relations {
            if r.sanctioned {
                r.score = (r.score - 0.8).clamp(-100.0, 100.0);
            }
            if r.at_war {
                let pa = self.countries[r.a_id].military.combat_power(&self.countries[r.a_id].tech);
                let pb = self.countries[r.b_id].military.combat_power(&self.countries[r.b_id].tech);
                if pa > pb * 1.15 {
                    self.countries[r.b_id].internal.war_weariness =
                        (self.countries[r.b_id].internal.war_weariness + 2.5).clamp(0.0, 100.0);
                } else if pb > pa * 1.15 {
                    self.countries[r.a_id].internal.war_weariness =
                        (self.countries[r.a_id].internal.war_weariness + 2.5).clamp(0.0, 100.0);
                }
                if self.countries[r.a_id].internal.war_weariness > 85.0
                    || self.countries[r.b_id].internal.war_weariness > 85.0
                {
                    r.at_war = false;
                    events.push(TurnEvent {
                        turn: self.turn,
                        country_code: self.countries[r.a_id].code.clone(),
                        category: "war".into(),
                        headline: format!(
                            "Ceasefire reached between {} and {} amid exhaustion",
                            self.countries[r.a_id].name, self.countries[r.b_id].name
                        ),
                    });
                }
            }
        }

        events
    }
}
