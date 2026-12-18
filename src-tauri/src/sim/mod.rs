pub mod diplomacy_ai;
pub mod goods;
pub mod pops_estates;
pub mod seed;
pub mod trade;
pub mod war_tech;

#[cfg(test)]
mod tests {
    use super::goods::Good;
    use super::pops_estates::EstateKind;
    use super::seed::create_modern_world;
    use super::trade::{Chokepoint, RouteStatus};
    use std::time::Instant;

    #[test]
    fn pop_shares_sum_to_100() {
        let world = create_modern_world();
        for c in &world.countries {
            let sum: f32 = c.internal.pops.iter().map(|p| p.share_pct).sum();
            assert!((sum - 100.0).abs() < 0.01, "{} pop sum was {}", c.name, sum);
        }
    }

    #[test]
    fn twelve_month_simulation_runs_fast_and_clean() {
        let mut world = create_modern_world();
        let start = Instant::now();
        for _ in 0..12 {
            let _events = world.advance_month();
        }
        let elapsed = start.elapsed();
        assert!(elapsed.as_millis() < 250, "12-month sim took {} ms", elapsed.as_millis());
        for c in &world.countries {
            assert!(c.economy.gdp.is_finite() && c.economy.gdp > 0.0);
            for s in c.economy.stockpile {
                assert!(s.is_finite() && s >= 0.0);
            }
            assert!(c.internal.stability >= 0.0 && c.internal.stability <= 100.0);
            assert!(c.military.readiness >= 0.0 && c.military.readiness <= 100.0);
        }
    }

    #[test]
    fn hormuz_blockade_throttles_seaborne_oil_route() {
        let mut world = create_modern_world();
        world.chokepoint_blockades.push((Chokepoint::Hormuz, 0.95));
        let _ = world.advance_month();
        let hormuz_route = world.routes.iter().find(|r| r.id == 1).unwrap();
        assert_eq!(hormuz_route.status, RouteStatus::Blockaded);
    }

    #[test]
    fn estate_privilege_toggle_updates_influence_and_reverts() {
        let mut world = create_modern_world();
        let before = world.countries[0].internal.estates[0].influence;
        assert!(world.countries[0].internal.toggle_privilege(EstateKind::Military, "Budget Autonomy"));
        assert!(world.countries[0].internal.estates[0].influence > before);
        assert!(!world.countries[0].internal.toggle_privilege(EstateKind::Military, "Budget Autonomy"));
        assert!((world.countries[0].internal.estates[0].influence - before).abs() < 0.01);
    }

    #[test]
    fn tech_and_arms_feed_combat_power() {
        let world = create_modern_world();
        let p0 = world.countries[0].military.combat_power(&world.countries[0].tech);
        let p1 = world.countries[1].military.combat_power(&world.countries[1].tech);
        assert!(p0 > 0.0 && p1 > 0.0);
        assert!(world.countries[0].economy.fulfillment_ratio(Good::Food) >= 0.0);
    }
}
