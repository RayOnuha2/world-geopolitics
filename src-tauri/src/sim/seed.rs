//! Modern-world seed dataset with realistic social strata (including caste/minority
//! divisions for India), industrial capacities, trade routes, and maritime chokepoints.

use crate::sim::diplomacy_ai::{Country, Relation, WorldState};
use crate::sim::goods::{EconomyState, Good, NUM_GOODS};
use crate::sim::pops_estates::{default_estates, CrisisKind, InternalState, SocialGroup};
use crate::sim::trade::{Chokepoint, RouteStatus, TradeRoute, TransportMode};
use crate::sim::war_tech::{MilitaryState, TechState};

fn make_sectors(pairs: &[(Good, f32)], base: f32) -> [f32; NUM_GOODS] {
    let mut s = [base; NUM_GOODS];
    for &(g, v) in pairs {
        s[g as usize] = v;
    }
    s
}

fn default_pops() -> Vec<SocialGroup> {
    vec![
        SocialGroup { key: "elite".into(), label: "Urban Elite".into(), share_pct: 10.0, wealth: 82.0, happiness: 70.0, clout: 32.0, militancy: 8.0, regional: false },
        SocialGroup { key: "middle".into(), label: "Middle Class".into(), share_pct: 30.0, wealth: 60.0, happiness: 62.0, clout: 28.0, militancy: 12.0, regional: false },
        SocialGroup { key: "working".into(), label: "Working Class".into(), share_pct: 35.0, wealth: 38.0, happiness: 52.0, clout: 22.0, militancy: 20.0, regional: false },
        SocialGroup { key: "rural".into(), label: "Rural / Agrarian".into(), share_pct: 20.0, wealth: 32.0, happiness: 50.0, clout: 12.0, militancy: 18.0, regional: false },
        SocialGroup { key: "minority".into(), label: "Regional / Minority".into(), share_pct: 5.0, wealth: 36.0, happiness: 48.0, clout: 6.0, militancy: 26.0, regional: true },
    ]
}

fn india_pops() -> Vec<SocialGroup> {
    vec![
        SocialGroup { key: "general".into(), label: "General / Forward".into(), share_pct: 20.0, wealth: 62.0, happiness: 64.0, clout: 26.0, militancy: 12.0, regional: false },
        SocialGroup { key: "obc".into(), label: "OBC".into(), share_pct: 41.0, wealth: 44.0, happiness: 56.0, clout: 34.0, militancy: 18.0, regional: false },
        SocialGroup { key: "sc".into(), label: "Scheduled Castes (SC)".into(), share_pct: 16.0, wealth: 32.0, happiness: 48.0, clout: 16.0, militancy: 25.0, regional: false },
        SocialGroup { key: "st".into(), label: "Scheduled Tribes (ST)".into(), share_pct: 9.0, wealth: 26.0, happiness: 45.0, clout: 9.0, militancy: 28.0, regional: true },
        SocialGroup { key: "minorities".into(), label: "Religious Minorities".into(), share_pct: 14.0, wealth: 38.0, happiness: 47.0, clout: 15.0, militancy: 26.0, regional: true },
    ]
}

fn usa_pops() -> Vec<SocialGroup> {
    vec![
        SocialGroup { key: "urban_prof".into(), label: "Urban Professionals".into(), share_pct: 28.0, wealth: 80.0, happiness: 66.0, clout: 34.0, militancy: 12.0, regional: false },
        SocialGroup { key: "working".into(), label: "Working Class / Heartland".into(), share_pct: 32.0, wealth: 48.0, happiness: 50.0, clout: 26.0, militancy: 24.0, regional: false },
        SocialGroup { key: "minorities".into(), label: "Minority Blocs".into(), share_pct: 24.0, wealth: 46.0, happiness: 52.0, clout: 22.0, militancy: 22.0, regional: false },
        SocialGroup { key: "rural".into(), label: "Rural / Conservative".into(), share_pct: 16.0, wealth: 52.0, happiness: 54.0, clout: 18.0, militancy: 20.0, regional: true },
    ]
}

pub fn create_modern_world() -> WorldState {
    let countries = vec![
        Country {
            id: 0, code: "IND".into(), name: "India".into(), population_m: 1440.0, lon: 78.9, lat: 22.5, bloc: "BRICS / Non-Aligned".into(),
            economy: EconomyState::new(make_sectors(&[(Good::Food, 150.0), (Good::Coal, 110.0), (Good::Steel, 85.0), (Good::ConsumerGoods, 120.0), (Good::ChemicalsFertilizer, 65.0), (Good::CrudeOil, 22.0), (Good::Semiconductors, 14.0), (Good::TelecomAi, 60.0), (Good::Arms, 32.0)], 28.0)),
            internal: InternalState { regime: "Democracy".into(), stability: 66.0, legitimacy: 68.0, corruption: 38.0, unrest: 22.0, war_weariness: 0.0, pops: india_pops(), estates: default_estates(), active_crisis: CrisisKind::None },
            military: MilitaryState { infantry: 120, armor: 38, artillery: 32, air_wings: 26, drone_units: 12, naval_fleets: 12, nuclear_deterrence: true, readiness: 78.0 },
            tech: TechState::new([4.5, 5.2, 4.8, 3.6, 4.4, 5.5]),
        },
        Country {
            id: 1, code: "USA".into(), name: "United States".into(), population_m: 340.0, lon: -98.5, lat: 39.8, bloc: "NATO".into(),
            economy: EconomyState::new(make_sectors(&[(Good::CrudeOil, 130.0), (Good::NaturalGas, 145.0), (Good::Food, 115.0), (Good::Semiconductors, 68.0), (Good::Finance, 120.0), (Good::TelecomAi, 110.0), (Good::DefenseRd, 90.0), (Good::Arms, 85.0), (Good::ShipsAircraft, 70.0)], 40.0)),
            internal: InternalState { regime: "Democracy".into(), stability: 62.0, legitimacy: 58.0, corruption: 20.0, unrest: 28.0, war_weariness: 5.0, pops: usa_pops(), estates: default_estates(), active_crisis: CrisisKind::None },
            military: MilitaryState { infantry: 85, armor: 42, artillery: 30, air_wings: 60, drone_units: 35, naval_fleets: 38, nuclear_deterrence: true, readiness: 90.0 },
            tech: TechState::new([8.5, 8.8, 7.6, 8.4, 8.0, 9.2]),
        },
        Country {
            id: 2, code: "CHN".into(), name: "China".into(), population_m: 1410.0, lon: 104.2, lat: 35.8, bloc: "BRICS / SCO".into(),
            economy: EconomyState::new(make_sectors(&[(Good::Coal, 200.0), (Good::RareEarths, 120.0), (Good::Steel, 180.0), (Good::Machinery, 140.0), (Good::Vehicles, 120.0), (Good::ConsumerGoods, 190.0), (Good::Semiconductors, 52.0), (Good::ShipsAircraft, 75.0), (Good::Arms, 68.0), (Good::CrudeOil, 45.0)], 55.0)),
            internal: InternalState { regime: "One-Party State".into(), stability: 72.0, legitimacy: 66.0, corruption: 32.0, unrest: 18.0, war_weariness: 0.0, pops: default_pops(), estates: default_estates(), active_crisis: CrisisKind::None },
            military: MilitaryState { infantry: 140, armor: 52, artillery: 44, air_wings: 45, drone_units: 32, naval_fleets: 28, nuclear_deterrence: true, readiness: 84.0 },
            tech: TechState::new([7.8, 7.6, 7.9, 6.8, 8.4, 8.0]),
        },
        Country {
            id: 3, code: "RUS".into(), name: "Russia".into(), population_m: 144.0, lon: 95.0, lat: 61.5, bloc: "CSTO / BRICS".into(),
            economy: EconomyState::new(make_sectors(&[(Good::CrudeOil, 135.0), (Good::NaturalGas, 140.0), (Good::Coal, 80.0), (Good::Metals, 70.0), (Good::Food, 75.0), (Good::Arms, 52.0), (Good::Semiconductors, 10.0)], 22.0)),
            internal: InternalState { regime: "Autocracy".into(), stability: 60.0, legitimacy: 58.0, corruption: 48.0, unrest: 24.0, war_weariness: 22.0, pops: default_pops(), estates: default_estates(), active_crisis: CrisisKind::None },
            military: MilitaryState { infantry: 95, armor: 46, artillery: 48, air_wings: 30, drone_units: 20, naval_fleets: 14, nuclear_deterrence: true, readiness: 74.0 },
            tech: TechState::new([5.8, 6.8, 6.2, 3.0, 4.2, 6.5]),
        },
        Country {
            id: 4, code: "DEU".into(), name: "Germany".into(), population_m: 84.0, lon: 10.4, lat: 51.1, bloc: "NATO / EU".into(),
            economy: EconomyState::new(make_sectors(&[(Good::Vehicles, 85.0), (Good::Machinery, 90.0), (Good::ChemicalsFertilizer, 65.0), (Good::Steel, 48.0), (Good::NaturalGas, 8.0), (Good::CrudeOil, 6.0)], 26.0)),
            internal: InternalState { regime: "Democracy".into(), stability: 70.0, legitimacy: 60.0, corruption: 12.0, unrest: 20.0, war_weariness: 0.0, pops: default_pops(), estates: default_estates(), active_crisis: CrisisKind::None },
            military: MilitaryState { infantry: 35, armor: 16, artillery: 14, air_wings: 16, drone_units: 8, naval_fleets: 8, nuclear_deterrence: false, readiness: 72.0 },
            tech: TechState::new([5.5, 6.0, 6.5, 6.2, 8.0, 6.0]),
        },
        Country {
            id: 5, code: "SAU".into(), name: "Saudi Arabia".into(), population_m: 36.0, lon: 45.0, lat: 23.8, bloc: "GCC".into(),
            economy: EconomyState::new(make_sectors(&[(Good::CrudeOil, 165.0), (Good::NaturalGas, 65.0), (Good::RefinedFuel, 70.0), (Good::Food, 8.0), (Good::Finance, 40.0)], 14.0)),
            internal: InternalState { regime: "Monarchy".into(), stability: 74.0, legitimacy: 70.0, corruption: 26.0, unrest: 14.0, war_weariness: 0.0, pops: default_pops(), estates: default_estates(), active_crisis: CrisisKind::None },
            military: MilitaryState { infantry: 28, armor: 12, artillery: 10, air_wings: 18, drone_units: 6, naval_fleets: 6, nuclear_deterrence: false, readiness: 76.0 },
            tech: TechState::new([4.0, 4.5, 5.5, 2.5, 4.0, 4.2]),
        },
        Country {
            id: 6, code: "JPN".into(), name: "Japan".into(), population_m: 123.0, lon: 138.2, lat: 36.2, bloc: "US-Aligned".into(),
            economy: EconomyState::new(make_sectors(&[(Good::Semiconductors, 62.0), (Good::Vehicles, 92.0), (Good::Machinery, 80.0), (Good::ShipsAircraft, 48.0), (Good::CrudeOil, 2.0), (Good::NaturalGas, 3.0)], 22.0)),
            internal: InternalState { regime: "Democracy".into(), stability: 78.0, legitimacy: 66.0, corruption: 10.0, unrest: 12.0, war_weariness: 0.0, pops: default_pops(), estates: default_estates(), active_crisis: CrisisKind::None },
            military: MilitaryState { infantry: 34, armor: 14, artillery: 12, air_wings: 22, drone_units: 10, naval_fleets: 18, nuclear_deterrence: false, readiness: 86.0 },
            tech: TechState::new([6.8, 7.0, 6.9, 8.2, 8.5, 7.2]),
        },
        Country {
            id: 7, code: "IRN".into(), name: "Iran".into(), population_m: 89.0, lon: 53.6, lat: 32.4, bloc: "Axis of Resistance".into(),
            economy: EconomyState::new(make_sectors(&[(Good::CrudeOil, 95.0), (Good::NaturalGas, 105.0), (Good::ChemicalsFertilizer, 40.0), (Good::Arms, 26.0), (Good::Semiconductors, 5.0)], 15.0)),
            internal: InternalState { regime: "Hybrid / Theocracy".into(), stability: 52.0, legitimacy: 44.0, corruption: 44.0, unrest: 36.0, war_weariness: 8.0, pops: default_pops(), estates: default_estates(), active_crisis: CrisisKind::None },
            military: MilitaryState { infantry: 62, armor: 18, artillery: 22, air_wings: 10, drone_units: 24, naval_fleets: 8, nuclear_deterrence: false, readiness: 68.0 },
            tech: TechState::new([5.4, 5.6, 4.5, 2.2, 3.2, 4.0]),
        },
    ];

    let routes = vec![
        TradeRoute { id: 1, from_id: 5, to_id: 0, good: Good::CrudeOil, volume: 28.0, tariff_rate: 0.04, transport: TransportMode::Sea, chokepoints: vec![Chokepoint::Hormuz], status: RouteStatus::Active },
        TradeRoute { id: 2, from_id: 3, to_id: 0, good: Good::CrudeOil, volume: 22.0, tariff_rate: 0.03, transport: TransportMode::Sea, chokepoints: vec![Chokepoint::Suez, Chokepoint::BabElMandeb], status: RouteStatus::Active },
        TradeRoute { id: 3, from_id: 5, to_id: 2, good: Good::CrudeOil, volume: 32.0, tariff_rate: 0.04, transport: TransportMode::Sea, chokepoints: vec![Chokepoint::Hormuz, Chokepoint::Malacca], status: RouteStatus::Active },
        TradeRoute { id: 4, from_id: 2, to_id: 1, good: Good::ConsumerGoods, volume: 35.0, tariff_rate: 0.15, transport: TransportMode::Sea, chokepoints: vec![], status: RouteStatus::Active },
        TradeRoute { id: 5, from_id: 2, to_id: 4, good: Good::RareEarths, volume: 18.0, tariff_rate: 0.05, transport: TransportMode::Sea, chokepoints: vec![Chokepoint::Malacca, Chokepoint::Suez], status: RouteStatus::Active },
        TradeRoute { id: 6, from_id: 6, to_id: 0, good: Good::Semiconductors, volume: 14.0, tariff_rate: 0.04, transport: TransportMode::Sea, chokepoints: vec![Chokepoint::Malacca], status: RouteStatus::Active },
        TradeRoute { id: 7, from_id: 1, to_id: 4, good: Good::NaturalGas, volume: 22.0, tariff_rate: 0.02, transport: TransportMode::Sea, chokepoints: vec![], status: RouteStatus::Active },
        TradeRoute { id: 8, from_id: 3, to_id: 2, good: Good::NaturalGas, volume: 26.0, tariff_rate: 0.02, transport: TransportMode::Land, chokepoints: vec![], status: RouteStatus::Active },
        TradeRoute { id: 9, from_id: 1, to_id: 0, good: Good::DefenseRd, volume: 10.0, tariff_rate: 0.02, transport: TransportMode::Sea, chokepoints: vec![], status: RouteStatus::Active },
    ];

    let relations = vec![
        Relation { a_id: 0, b_id: 1, score: 52.0, allied: false, sanctioned: false, at_war: false },
        Relation { a_id: 0, b_id: 2, score: -18.0, allied: false, sanctioned: false, at_war: false },
        Relation { a_id: 0, b_id: 3, score: 45.0, allied: false, sanctioned: false, at_war: false },
        Relation { a_id: 1, b_id: 2, score: -42.0, allied: false, sanctioned: true, at_war: false },
        Relation { a_id: 1, b_id: 3, score: -68.0, allied: false, sanctioned: true, at_war: false },
        Relation { a_id: 1, b_id: 4, score: 78.0, allied: true, sanctioned: false, at_war: false },
        Relation { a_id: 1, b_id: 6, score: 82.0, allied: true, sanctioned: false, at_war: false },
        Relation { a_id: 1, b_id: 7, score: -74.0, allied: false, sanctioned: true, at_war: false },
        Relation { a_id: 2, b_id: 3, score: 58.0, allied: false, sanctioned: false, at_war: false },
        Relation { a_id: 5, b_id: 7, score: -25.0, allied: false, sanctioned: false, at_war: false },
    ];

    WorldState {
        turn: 0,
        year: 2026,
        month: 1,
        player_country_id: 0, // Default to India
        countries,
        routes,
        relations,
        chokepoint_blockades: vec![],
    }
}
