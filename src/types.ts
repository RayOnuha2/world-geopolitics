export interface SocialGroup {
  key: string;
  label: string;
  share_pct: number;
  wealth: number;
  happiness: number;
  clout: number;
  militancy: number;
  regional: boolean;
}

export interface Estate {
  kind: "Military" | "Business" | "Bureaucracy" | "Traditional";
  influence: number;
  loyalty: number;
  privileges: string[];
}

export interface EconomyState {
  sector_level: number[];
  output: number[];
  consumption: number[];
  stockpile: number[];
  price: number[];
  gdp: number;
  growth_pct: number;
  treasury: number;
  debt: number;
  inflation_pct: number;
}

export interface InternalState {
  regime: string;
  stability: number;
  legitimacy: number;
  corruption: number;
  unrest: number;
  war_weariness: number;
  pops: SocialGroup[];
  estates: Estate[];
  active_crisis: string;
}

export interface MilitaryState {
  infantry: number;
  armor: number;
  artillery: number;
  air_wings: number;
  drone_units: number;
  naval_fleets: number;
  nuclear_deterrence: boolean;
  readiness: number;
}

export interface TechState {
  levels: number[];
  active_focus: string;
}

export interface Country {
  id: number;
  code: string;
  name: string;
  population_m: number;
  lon: number;
  lat: number;
  bloc: string;
  economy: EconomyState;
  internal: InternalState;
  military: MilitaryState;
  tech: TechState;
}

export interface TradeRoute {
  id: number;
  from_id: number;
  to_id: number;
  good: string;
  volume: number;
  tariff_rate: number;
  transport: "Land" | "Sea";
  chokepoints: string[];
  status: "Active" | "Sanctioned" | "Blockaded";
}

export interface WorldState {
  turn: number;
  year: number;
  month: number;
  player_country_id: number;
  countries: Country[];
  routes: TradeRoute[];
}

export interface RostraPost {
  id: number;
  turn: number;
  author_code: string;
  author_handle: string;
  reply_to_id: number | null;
  body: string;
  sentiment: string;
}

export const GOOD_NAMES = [
  "Crude Oil", "Natural Gas", "Coal", "Iron & Metals", "Rare Earths", "Food & Grain", "Timber",
  "Electricity", "Refined Fuel", "Steel & Alloys", "Chemicals & Fertilizer", "Construction",
  "Machinery", "Semiconductors", "Vehicles & Autos", "Consumer Goods", "Ships & Aircraft", "Arms & Munitions",
  "Finance", "Logistics", "Telecom & AI", "Defense R&D",
];

export const TECH_NAMES = [
  "Drones, AI & EW",
  "Missiles & Air Defense",
  "Energy, Grid & Nuclear",
  "Semiconductors & Computing",
  "Automation & Logistics",
  "Space, Satellites & Cyber",
];
