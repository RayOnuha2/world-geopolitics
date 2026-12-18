import { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import maplibregl from "maplibre-gl";
import "maplibre-gl/dist/maplibre-gl.css";
import { GOOD_NAMES, RostraPost, TECH_NAMES, WorldState } from "./types";

type TabKey = "overview" | "economy" | "pops" | "military" | "rostra";

const MONTHS = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

export default function App() {
  const [world, setWorld] = useState<WorldState | null>(null);
  const [rostra, setRostra] = useState<RostraPost[]>([]);
  const [selectedId, setSelectedId] = useState<number>(0);
  const [tab, setTab] = useState<TabKey>("overview");
  const mapNode = useRef<HTMLDivElement | null>(null);
  const mapRef = useRef<maplibregl.Map | null>(null);

  useEffect(() => {
    invoke<WorldState>("get_world")
      .then((w) => {
        setWorld(w);
        setSelectedId(w.player_country_id);
      })
      .catch(() => {
        setWorld(null);
      });
  }, []);

  useEffect(() => {
    if (!mapNode.current || mapRef.current) return;
    const map = new maplibregl.Map({
      container: mapNode.current,
      style: {
        version: 8,
        sources: {},
        layers: [
          {
            id: "bg",
            type: "background",
            paint: { "background-color": "#0b1422" },
          },
        ],
      },
      center: [45, 25],
      zoom: 1.7,
    });
    mapRef.current = map;
    return () => {
      map.remove();
      mapRef.current = null;
    };
  }, []);

  const handleAdvance = async () => {
    const [nextWorld, nextFeed] = await invoke<[WorldState, RostraPost[]]>("advance_turn");
    setWorld(nextWorld);
    setRostra(nextFeed);
  };

  const country = world?.countries.find((c) => c.id === selectedId) ?? world?.countries[0];

  return (
    <div className="app">
      <header className="topbar">
        <div className="brand">WORLD GEOPOLITICS</div>
        <div className="controls">
          <span className="pill">
            {world ? `${MONTHS[(world.month - 1) % 12]} ${world.year} · Turn ${world.turn}` : "Rust Engine Offline"}
          </span>
          <button className="btn" onClick={handleAdvance} disabled={!world}>
            Advance Month
          </button>
        </div>
      </header>

      <div className="workspace">
        <div className="map-pane">
          <div ref={mapNode} className="map-canvas" />
        </div>

        <aside className="sidebar">
          <div className="tabs">
            {(["overview", "economy", "pops", "military", "rostra"] as TabKey[]).map((t) => (
              <button key={t} className={`tab ${tab === t ? "active" : ""}`} onClick={() => setTab(t)}>
                {t.toUpperCase()}
              </button>
            ))}
          </div>

          <div className="panel-body">
            {!world && (
              <div className="card">
                <h3>Run via Tauri Desktop</h3>
                <p style={{ fontSize: 12, color: "#8b949e", lineHeight: 1.5 }}>
                  Launch with <code>npm run tauri dev</code> to connect the native Rust simulation engine and SQLite database.
                </p>
              </div>
            )}

            {world && (
              <div className="country-list">
                {world.countries.map((c) => (
                  <button
                    key={c.id}
                    className={`chip ${c.id === selectedId ? "selected" : ""}`}
                    onClick={() => setSelectedId(c.id)}
                  >
                    {c.code}
                  </button>
                ))}
              </div>
            )}

            {country && tab === "overview" && (
              <>
                <div className="card">
                  <h3>{country.name} · {country.bloc}</h3>
                  <div className="stat-grid">
                    <div><div className="stat-label">Regime</div><div className="stat-val">{country.internal.regime}</div></div>
                    <div><div className="stat-label">Population</div><div className="stat-val">{country.population_m.toFixed(0)}M</div></div>
                    <div><div className="stat-label">GDP</div><div className="stat-val">{country.economy.gdp.toFixed(0)}</div></div>
                    <div><div className="stat-label">Growth</div><div className="stat-val">{country.economy.growth_pct.toFixed(1)}%</div></div>
                    <div><div className="stat-label">Inflation</div><div className="stat-val">{country.economy.inflation_pct.toFixed(1)}%</div></div>
                    <div><div className="stat-label">Stability</div><div className="stat-val">{country.internal.stability.toFixed(0)} / 100</div></div>
                    <div><div className="stat-label">Unrest</div><div className="stat-val">{country.internal.unrest.toFixed(0)} / 100</div></div>
                    <div><div className="stat-label">Crisis</div><div className="stat-val">{country.internal.active_crisis}</div></div>
                  </div>
                </div>
              </>
            )}

            {country && tab === "economy" && (
              <div className="card">
                <h3>22-Good 3-Tier Supply Chain</h3>
                {GOOD_NAMES.map((name, i) => (
                  <div className="row" key={name}>
                    <span>{name}</span>
                    <span>
                      {country.economy.output[i].toFixed(1)} / {country.economy.consumption[i].toFixed(1)}
                      <span className="badge" style={{ marginLeft: 6 }}>
                        {country.economy.stockpile[i].toFixed(0)}
                      </span>
                    </span>
                  </div>
                ))}
              </div>
            )}

            {country && tab === "pops" && (
              <>
                <div className="card">
                  <h3>Social Strata (Pops)</h3>
                  {country.internal.pops.map((p) => (
                    <div key={p.key} style={{ marginBottom: 8 }}>
                      <div className="row" style={{ borderBottom: "none", padding: 0 }}>
                        <span>{p.label} ({p.share_pct.toFixed(0)}%)</span>
                        <span className={`badge ${p.happiness < 42 ? "warn" : ""}`}>
                          Happy {p.happiness.toFixed(0)} · Mil {p.militancy.toFixed(0)}
                        </span>
                      </div>
                      <div className="bar-wrap">
                        <div className="bar-fill" style={{ width: `${Math.min(100, Math.max(0, p.happiness))}%` }} />
                      </div>
                    </div>
                  ))}
                </div>
                <div className="card">
                  <h3>Institutional Estates</h3>
                  {country.internal.estates.map((e) => (
                    <div className="row" key={e.kind}>
                      <span>{e.kind}</span>
                      <span>Inf {e.influence.toFixed(0)} · Loy {e.loyalty.toFixed(0)}</span>
                    </div>
                  ))}
                </div>
              </>
            )}

            {country && tab === "military" && (
              <>
                <div className="card">
                  <h3>Forces & Logistics (Readiness {country.military.readiness.toFixed(0)}%)</h3>
                  <div className="stat-grid">
                    <div><div className="stat-label">Infantry</div><div className="stat-val">{country.military.infantry}</div></div>
                    <div><div className="stat-label">Armor</div><div className="stat-val">{country.military.armor}</div></div>
                    <div><div className="stat-label">Artillery</div><div className="stat-val">{country.military.artillery}</div></div>
                    <div><div className="stat-label">Air Wings</div><div className="stat-val">{country.military.air_wings}</div></div>
                    <div><div className="stat-label">Drones / EW</div><div className="stat-val">{country.military.drone_units}</div></div>
                    <div><div className="stat-label">Naval Fleets</div><div className="stat-val">{country.military.naval_fleets}</div></div>
                  </div>
                </div>
                <div className="card">
                  <h3>6-Branch Tech Tree</h3>
                  {TECH_NAMES.map((name, i) => (
                    <div className="row" key={name}>
                      <span>{name}</span>
                      <span className="badge">Lvl {country.tech.levels[i].toFixed(2)}</span>
                    </div>
                  ))}
                </div>
              </>
            )}

            {tab === "rostra" && (
              <div className="card">
                <h3>Rostra Feed</h3>
                {rostra.length === 0 && (
                  <p style={{ fontSize: 12, color: "#8b949e" }}>Advance a month to generate AI perspective posts and replies.</p>
                )}
                {rostra.slice().reverse().map((p) => (
                  <div key={p.id} className={`post ${p.reply_to_id ? "reply" : ""}`} style={{ marginBottom: 10 }}>
                    <div className="post-head">{p.author_handle} · Turn {p.turn} · {p.sentiment}</div>
                    <div className="post-body">{p.body}</div>
                  </div>
                ))}
              </div>
            )}
          </div>
        </aside>
      </div>
    </div>
  );
}
