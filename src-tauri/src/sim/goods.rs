//! Compact, data-oriented 22-good 3-tier industrial economy.
//!
//! All goods per country live in fixed-size `[f32; NUM_GOODS]` arrays so the
//! entire 200-nation global economy fits comfortably inside L2 cache (< 1 MB).

use serde::{Deserialize, Serialize};

pub const NUM_GOODS: usize = 22;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(usize)]
pub enum Good {
    // Tier 1: Extraction & Primary (7)
    CrudeOil = 0,
    NaturalGas = 1,
    Coal = 2,
    Metals = 3,
    RareEarths = 4,
    Food = 5,
    Timber = 6,

    // Tier 2: Manufacturing & Heavy Industry (11)
    Electricity = 7,
    RefinedFuel = 8,
    Steel = 9,
    ChemicalsFertilizer = 10,
    Construction = 11,
    Machinery = 12,
    Semiconductors = 13,
    Vehicles = 14,
    ConsumerGoods = 15,
    ShipsAircraft = 16,
    Arms = 17,

    // Tier 3: Modern Services & Power (4)
    Finance = 18,
    Logistics = 19,
    TelecomAi = 20,
    DefenseRd = 21,
}

impl Good {
    pub const ALL: [Good; NUM_GOODS] = [
        Good::CrudeOil,
        Good::NaturalGas,
        Good::Coal,
        Good::Metals,
        Good::RareEarths,
        Good::Food,
        Good::Timber,
        Good::Electricity,
        Good::RefinedFuel,
        Good::Steel,
        Good::ChemicalsFertilizer,
        Good::Construction,
        Good::Machinery,
        Good::Semiconductors,
        Good::Vehicles,
        Good::ConsumerGoods,
        Good::ShipsAircraft,
        Good::Arms,
        Good::Finance,
        Good::Logistics,
        Good::TelecomAi,
        Good::DefenseRd,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Good::CrudeOil => "Crude Oil",
            Good::NaturalGas => "Natural Gas",
            Good::Coal => "Coal",
            Good::Metals => "Iron & Metals",
            Good::RareEarths => "Rare Earths",
            Good::Food => "Food & Grain",
            Good::Timber => "Timber",
            Good::Electricity => "Electricity",
            Good::RefinedFuel => "Refined Fuel",
            Good::Steel => "Steel & Alloys",
            Good::ChemicalsFertilizer => "Chemicals & Fertilizer",
            Good::Construction => "Construction",
            Good::Machinery => "Machinery",
            Good::Semiconductors => "Semiconductors",
            Good::Vehicles => "Vehicles & Autos",
            Good::ConsumerGoods => "Consumer Goods",
            Good::ShipsAircraft => "Ships & Aircraft",
            Good::Arms => "Arms & Munitions",
            Good::Finance => "Finance",
            Good::Logistics => "Logistics",
            Good::TelecomAi => "Telecom & AI",
            Good::DefenseRd => "Defense R&D",
        }
    }

    pub fn tier(self) -> u8 {
        match self as usize {
            0..=6 => 1,
            7..=17 => 2,
            _ => 3,
        }
    }

    pub fn base_price(self) -> f32 {
        match self {
            Good::CrudeOil => 1.4,
            Good::NaturalGas => 1.2,
            Good::Coal => 0.7,
            Good::Metals => 0.9,
            Good::RareEarths => 2.5,
            Good::Food => 0.8,
            Good::Timber => 0.6,
            Good::Electricity => 1.0,
            Good::RefinedFuel => 1.8,
            Good::Steel => 1.3,
            Good::ChemicalsFertilizer => 1.5,
            Good::Construction => 1.2,
            Good::Machinery => 2.4,
            Good::Semiconductors => 4.2,
            Good::Vehicles => 2.2,
            Good::ConsumerGoods => 1.3,
            Good::ShipsAircraft => 4.5,
            Good::Arms => 3.2,
            Good::Finance => 2.6,
            Good::Logistics => 1.6,
            Good::TelecomAi => 3.8,
            Good::DefenseRd => 4.0,
        }
    }
}

/// Static production recipe: inputs consumed per unit of output produced.
pub struct Recipe {
    pub good: Good,
    pub inputs: &'static [(Good, f32)],
}

pub const RECIPES: &[Recipe] = &[
    Recipe { good: Good::Electricity, inputs: &[(Good::Coal, 0.25), (Good::NaturalGas, 0.25)] },
    Recipe { good: Good::RefinedFuel, inputs: &[(Good::CrudeOil, 0.85), (Good::Electricity, 0.10)] },
    Recipe { good: Good::Steel, inputs: &[(Good::Metals, 0.65), (Good::Coal, 0.20), (Good::Electricity, 0.15)] },
    Recipe { good: Good::ChemicalsFertilizer, inputs: &[(Good::NaturalGas, 0.35), (Good::CrudeOil, 0.20)] },
    Recipe { good: Good::Construction, inputs: &[(Good::Steel, 0.25), (Good::Timber, 0.25), (Good::Metals, 0.15)] },
    Recipe { good: Good::Machinery, inputs: &[(Good::Steel, 0.40), (Good::Electricity, 0.20), (Good::Metals, 0.15)] },
    Recipe { good: Good::Semiconductors, inputs: &[(Good::RareEarths, 0.40), (Good::ChemicalsFertilizer, 0.20), (Good::Electricity, 0.35)] },
    Recipe { good: Good::Vehicles, inputs: &[(Good::Steel, 0.30), (Good::Machinery, 0.20), (Good::Semiconductors, 0.10)] },
    Recipe { good: Good::ConsumerGoods, inputs: &[(Good::Electricity, 0.15), (Good::ChemicalsFertilizer, 0.15), (Good::Timber, 0.10)] },
    Recipe { good: Good::ShipsAircraft, inputs: &[(Good::Steel, 0.45), (Good::Machinery, 0.35), (Good::Semiconductors, 0.20)] },
    Recipe { good: Good::Arms, inputs: &[(Good::Steel, 0.35), (Good::ChemicalsFertilizer, 0.25), (Good::Semiconductors, 0.15)] },
    Recipe { good: Good::Finance, inputs: &[(Good::TelecomAi, 0.15), (Good::Electricity, 0.05)] },
    Recipe { good: Good::Logistics, inputs: &[(Good::RefinedFuel, 0.30), (Good::Vehicles, 0.10)] },
    Recipe { good: Good::TelecomAi, inputs: &[(Good::Semiconductors, 0.35), (Good::Electricity, 0.30)] },
    Recipe { good: Good::DefenseRd, inputs: &[(Good::Semiconductors, 0.30), (Good::TelecomAi, 0.25), (Good::Finance, 0.15)] },
];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EconomyState {
    /// Installed industrial / extraction capacity per good.
    pub sector_level: [f32; NUM_GOODS],
    /// Actual output achieved this month after input bottlenecks & modifiers.
    pub output: [f32; NUM_GOODS],
    /// Total domestic consumption (recipe inputs + civilian + military).
    pub consumption: [f32; NUM_GOODS],
    /// Reserve stockpiles (non-negative).
    pub stockpile: [f32; NUM_GOODS],
    /// Dynamic local price multiplier (clamped 0.4..=3.5).
    pub price: [f32; NUM_GOODS],
    /// Net trade flow applied this month (+import / -export).
    pub net_trade: [f32; NUM_GOODS],
    pub gdp: f32,
    pub growth_pct: f32,
    pub treasury: f32,
    pub debt: f32,
    pub inflation_pct: f32,
}

impl EconomyState {
    pub fn new(sector_level: [f32; NUM_GOODS]) -> Self {
        let mut price = [1.0f32; NUM_GOODS];
        let mut stockpile = [0.0f32; NUM_GOODS];
        for g in Good::ALL {
            let i = g as usize;
            price[i] = g.base_price();
            stockpile[i] = (sector_level[i] * 2.0).max(5.0);
        }
        Self {
            sector_level,
            output: [0.0; NUM_GOODS],
            consumption: [0.0; NUM_GOODS],
            stockpile,
            price,
            net_trade: [0.0; NUM_GOODS],
            gdp: 100.0,
            growth_pct: 2.0,
            treasury: 20.0,
            debt: 40.0,
            inflation_pct: 2.5,
        }
    }

    /// Run one deterministic monthly production & consumption tick.
    /// `efficiency_mult` comes from stability, estate modifiers, and tech bonuses.
    /// `military_demand` is the extra consumption from active forces & wars.
    pub fn tick_month(&mut self, population_m: f32, efficiency_mult: f32, military_demand: &[f32; NUM_GOODS]) {
        let mut output = [0.0f32; NUM_GOODS];
        let mut consumption = *military_demand;

        // Civilian baseline demand scaled by population (in millions).
        let pop = population_m.max(1.0);
        consumption[Good::Food as usize] += pop * 0.08;
        consumption[Good::Electricity as usize] += pop * 0.05;
        consumption[Good::RefinedFuel as usize] += pop * 0.03;
        consumption[Good::ConsumerGoods as usize] += pop * 0.06;
        consumption[Good::Construction as usize] += pop * 0.015;
        consumption[Good::Finance as usize] += pop * 0.01;
        consumption[Good::TelecomAi as usize] += pop * 0.01;

        // Tier 1 extraction produces directly from sector capacity.
        for i in 0..7 {
            let produced = (self.sector_level[i] * efficiency_mult).max(0.0);
            output[i] = produced;
            self.stockpile[i] += produced;
        }

        // Tier 2 & 3 cascading supply chain: check available inputs from stockpile.
        for recipe in RECIPES {
            let out_i = recipe.good as usize;
            let target = (self.sector_level[out_i] * efficiency_mult).max(0.0);
            if target <= 0.0 {
                continue;
            }
            let mut ratio = 1.0f32;
            for &(in_good, qty) in recipe.inputs {
                let needed = target * qty;
                if needed > 0.0 {
                    let avail = self.stockpile[in_good as usize].max(0.0);
                    ratio = ratio.min((avail / needed).clamp(0.0, 1.0));
                }
            }
            // Floor at 15% from informal/recycled domestic supply so economies slow gracefully.
            let actual_ratio = if ratio < 0.15 { 0.15 * ratio / 0.15_f32.max(ratio) } else { ratio };
            let produced = target * actual_ratio;
            for &(in_good, qty) in recipe.inputs {
                let used = produced * qty;
                let in_i = in_good as usize;
                self.stockpile[in_i] = (self.stockpile[in_i] - used).max(0.0);
                consumption[in_i] += used;
            }
            output[out_i] = produced;
            self.stockpile[out_i] += produced;
        }

        // Apply net trade flows and final consumption.
        let mut gdp_raw = 0.0f32;
        let mut scarcity_sum = 0.0f32;
        let mut tracked_essentials = 0.0f32;

        for g in Good::ALL {
            let i = g as usize;
            self.stockpile[i] = (self.stockpile[i] + self.net_trade[i]).max(0.0);
            self.stockpile[i] = (self.stockpile[i] - consumption[i]).max(0.0);
            // Cap reserves to keep numbers realistic & bounded.
            let cap = (self.sector_level[i] * 24.0 + consumption[i] * 12.0).max(50.0);
            self.stockpile[i] = self.stockpile[i].min(cap);

            // Dynamic local price from supply/demand ratio.
            let supply = (output[i] + self.net_trade[i].max(0.0) + self.stockpile[i] * 0.15).max(0.01);
            let demand = consumption[i].max(0.01);
            let pressure = (demand / supply).clamp(0.4, 3.5);
            self.price[i] = (self.price[i] * 0.7 + g.base_price() * pressure * 0.3)
                .clamp(g.base_price() * 0.4, g.base_price() * 3.5);

            gdp_raw += output[i] * g.base_price();
            if matches!(g, Good::Food | Good::Electricity | Good::RefinedFuel | Good::ConsumerGoods) {
                scarcity_sum += (pressure - 1.0).max(0.0);
                tracked_essentials += 1.0;
            }
        }

        let new_gdp = (gdp_raw * 2.5).max(1.0);
        let prev_gdp = self.gdp.max(1.0);
        self.growth_pct = (((new_gdp - prev_gdp) / prev_gdp) * 100.0 * 12.0).clamp(-20.0, 20.0);
        self.gdp = new_gdp;

        let target_infl = 2.0 + (scarcity_sum / tracked_essentials.max(1.0)) * 9.0;
        self.inflation_pct = (self.inflation_pct * 0.8 + target_infl * 0.2).clamp(-2.0, 45.0);

        // Simple fiscal tick: tax revenue minus debt service.
        let tax_rev = self.gdp * 0.018;
        let debt_service = self.debt * 0.0035;
        self.treasury += tax_rev - debt_service;
        if self.treasury < 0.0 {
            self.debt += -self.treasury;
            self.treasury = 0.0;
        }

        self.output = output;
        self.consumption = consumption;
        self.net_trade = [0.0; NUM_GOODS];
    }

    /// 0.0 = severe shortage, 1.0 = fully supplied.
    pub fn fulfillment_ratio(&self, good: Good) -> f32 {
        let i = good as usize;
        let avail = self.output[i] + self.stockpile[i] * 0.25;
        let need = self.consumption[i].max(0.01);
        (avail / need).clamp(0.0, 1.0)
    }
}
