//! Bilateral trade routes, tariffs, sanctions/embargoes, and maritime chokepoints.

use serde::{Deserialize, Serialize};
use crate::sim::goods::{EconomyState, Good};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Chokepoint {
    Hormuz,
    Suez,
    Malacca,
    BabElMandeb,
    Panama,
    TurkishStraits,
    Gibraltar,
}

impl Chokepoint {
    pub fn name(self) -> &'static str {
        match self {
            Chokepoint::Hormuz => "Strait of Hormuz",
            Chokepoint::Suez => "Suez Canal",
            Chokepoint::Malacca => "Strait of Malacca",
            Chokepoint::BabElMandeb => "Bab-el-Mandeb",
            Chokepoint::Panama => "Panama Canal",
            Chokepoint::TurkishStraits => "Turkish Straits",
            Chokepoint::Gibraltar => "Strait of Gibraltar",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TransportMode {
    Land,
    Sea,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RouteStatus {
    Active,
    Sanctioned,
    Blockaded,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradeRoute {
    pub id: u32,
    pub from_id: usize,
    pub to_id: usize,
    pub good: Good,
    pub volume: f32,
    pub tariff_rate: f32,
    pub transport: TransportMode,
    pub chokepoints: Vec<Chokepoint>,
    pub status: RouteStatus,
}

/// Apply all active trade routes between countries, throttling seaborne flows
/// passing through blockaded chokepoints and collecting tariff revenue.
pub fn clear_trade(
    routes: &mut [TradeRoute],
    economies: &mut [EconomyState],
    chokepoint_blockade: &[(Chokepoint, f32)],
) {
    for route in routes.iter_mut() {
        if route.status == RouteStatus::Sanctioned {
            continue;
        }
        let mut throughput = 1.0f32;
        if route.transport == TransportMode::Sea {
            for cp in &route.chokepoints {
                if let Some((_, pressure)) = chokepoint_blockade.iter().find(|(c, _)| c == cp) {
                    throughput *= (1.0 - pressure.clamp(0.0, 0.95));
                }
            }
        }
        if throughput < 0.08 {
            route.status = RouteStatus::Blockaded;
            continue;
        }
        route.status = RouteStatus::Active;

        let gi = route.good as usize;
        let max_export = economies[route.from_id].stockpile[gi].max(0.0) * 0.6;
        let traded = (route.volume * throughput).min(max_export);
        if traded <= 0.0 {
            continue;
        }

        let unit_price = economies[route.from_id].price[gi];
        let trade_value = traded * unit_price;
        let tariff_rev = trade_value * route.tariff_rate.clamp(0.0, 0.8);

        economies[route.from_id].net_trade[gi] -= traded;
        economies[route.to_id].net_trade[gi] += traded;

        economies[route.from_id].treasury += trade_value * 0.12;
        economies[route.to_id].treasury += tariff_rev * 0.12 - trade_value * 0.06;
    }
}
