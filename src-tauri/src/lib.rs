pub mod db;
pub mod llm;
pub mod sim;

#[cfg(feature = "desktop")]
use std::sync::Mutex;
#[cfg(feature = "desktop")]
use tauri::State;

#[cfg(feature = "desktop")]
pub struct AppState {
    pub world: Mutex<sim::diplomacy_ai::WorldState>,
    pub rostra: Mutex<Vec<llm::rostra_worker::RostraPost>>,
    pub next_post_id: Mutex<u64>,
}

#[cfg(feature = "desktop")]
#[tauri::command]
fn get_world(state: State<'_, AppState>) -> sim::diplomacy_ai::WorldState {
    state.world.lock().unwrap().clone()
}

#[cfg(feature = "desktop")]
#[tauri::command]
fn advance_turn(state: State<'_, AppState>) -> (sim::diplomacy_ai::WorldState, Vec<llm::rostra_worker::RostraPost>) {
    let mut world = state.world.lock().unwrap();
    let events = world.advance_month();
    let mut next_id = state.next_post_id.lock().unwrap();
    let new_posts = llm::rostra_worker::generate_turn_posts(&world, &events, &mut next_id);
    let mut feed = state.rostra.lock().unwrap();
    feed.extend(new_posts.clone());
    (world.clone(), feed.clone())
}

#[cfg(feature = "desktop")]
#[tauri::command]
fn toggle_estate_privilege(
    state: State<'_, AppState>,
    country_id: usize,
    estate: String,
    privilege: String,
) -> sim::diplomacy_ai::WorldState {
    let mut world = state.world.lock().unwrap();
    if let Some(c) = world.countries.get_mut(country_id) {
        let kind = match estate.as_str() {
            "Military" => sim::pops_estates::EstateKind::Military,
            "Business" => sim::pops_estates::EstateKind::Business,
            "Bureaucracy" => sim::pops_estates::EstateKind::Bureaucracy,
            _ => sim::pops_estates::EstateKind::Traditional,
        };
        c.internal.toggle_privilege(kind, &privilege);
    }
    world.clone()
}

#[cfg(feature = "desktop")]
pub fn run() {
    let mut world = sim::seed::create_modern_world();
    let initial_events = world.advance_month();
    let mut next_id = 1u64;
    let initial_posts = llm::rostra_worker::generate_turn_posts(&world, &initial_events, &mut next_id);

    tauri::Builder::default()
        .manage(AppState {
            world: Mutex::new(world),
            rostra: Mutex::new(initial_posts),
            next_post_id: Mutex::new(next_id),
        })
        .invoke_handler(tauri::generate_handler![get_world, advance_turn, toggle_estate_privilege])
        .run(tauri::generate_context!())
        .expect("error while running World Geopolitics");
}
