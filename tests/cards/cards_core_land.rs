//! Behaviour tests for the lands of the core sets (Alpha to Core Set 2021):
//! each test plays, activates or triggers the card and checks the result
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

// ----- Cathedral of War ---------------------------------------------------------

/// "This land enters tapped. Exalted. {T}: Add {C}."
#[test]
fn cathedral_of_war_enters_tapped_and_exalts() {
    let s = Scenario::new()
        .hand(P0, &[CATHEDRAL_OF_WAR])
        .battlefield(P0, &[BEAR_CUB])
        .build();
    let s = play_land(&s, P0, &CATHEDRAL_OF_WAR);
    let cathedral = s.find_on_battlefield(P0, &CATHEDRAL_OF_WAR).unwrap();
    assert!(s.object(cathedral).unwrap().tapped);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = resolve_top(&attack(&s, P0, &[bear], P1));
    assert_eq!(s.power(bear), Some(3));
}

// ----- Original dual lands --------------------------------------------------------

/// Taps a land's `ability` for `mana` and returns the result.
fn tap_for(s: &GameState, land: &OracleId, ability: usize, mana: ManaType) -> GameState {
    let id = s.find_on_battlefield(P0, land).unwrap();
    activate_for_mana(s, P0, id, ability, Payment::default(), mana).unwrap()
}

/// Badlands: "(Swamp Mountain) ({T}: Add {B} or {R}.)"
#[test]
fn badlands_is_a_swamp_mountain_tapping_for_black_or_red() {
    let s = Scenario::new().battlefield(P0, &[BADLANDS]).build();
    let id = s.find_on_battlefield(P0, &BADLANDS).unwrap();
    let c = s.characteristics(id).unwrap();
    assert!(c.has_subtype("Swamp") && c.has_subtype("Mountain"));
    let red = tap_for(&s, &BADLANDS, 0, ManaType::Red);
    assert_eq!(red.player(P0).mana_pool.get(ManaType::Red), 1);
    let black = tap_for(&s, &BADLANDS, 0, ManaType::Black);
    assert_eq!(black.player(P0).mana_pool.get(ManaType::Black), 1);
}

/// Bayou: "(Swamp Forest) ({T}: Add {B} or {G}.)"
#[test]
fn bayou_is_a_swamp_forest_tapping_for_black_or_green() {
    let s = Scenario::new().battlefield(P0, &[BAYOU]).build();
    let id = s.find_on_battlefield(P0, &BAYOU).unwrap();
    let c = s.characteristics(id).unwrap();
    assert!(c.has_subtype("Swamp") && c.has_subtype("Forest"));
    let green = tap_for(&s, &BAYOU, 0, ManaType::Green);
    assert_eq!(green.player(P0).mana_pool.get(ManaType::Green), 1);
}

/// Checks an original dual land: it has both basic land types and taps for
/// either colour.
fn check_dual(land: &OracleId, types: [&str; 2], colors: [ManaType; 2]) {
    let s = Scenario::new()
        .battlefield(P0, std::slice::from_ref(land))
        .build();
    let id = s.find_on_battlefield(P0, land).unwrap();
    let c = s.characteristics(id).unwrap();
    assert!(c.has_subtype(types[0]) && c.has_subtype(types[1]));
    for color in colors {
        let s = tap_for(&s, land, 0, color);
        assert_eq!(s.player(P0).mana_pool.get(color), 1);
    }
}

/// Scrubland: "(Plains Swamp) ({T}: Add {W} or {B}.)"
#[test]
fn scrubland_is_a_plains_swamp_tapping_for_white_or_black() {
    check_dual(
        &SCRUBLAND,
        ["Plains", "Swamp"],
        [ManaType::White, ManaType::Black],
    );
}

/// Taiga: "(Mountain Forest) ({T}: Add {R} or {G}.)"
#[test]
fn taiga_is_a_mountain_forest_tapping_for_red_or_green() {
    check_dual(
        &TAIGA,
        ["Mountain", "Forest"],
        [ManaType::Red, ManaType::Green],
    );
}

/// Tropical Island: "(Forest Island) ({T}: Add {G} or {U}.)"
#[test]
fn tropical_island_is_a_forest_island_tapping_for_green_or_blue() {
    check_dual(
        &TROPICAL_ISLAND,
        ["Forest", "Island"],
        [ManaType::Green, ManaType::Blue],
    );
}

/// Tundra: "(Plains Island) ({T}: Add {W} or {U}.)"
#[test]
fn tundra_is_a_plains_island_tapping_for_white_or_blue() {
    check_dual(
        &TUNDRA,
        ["Plains", "Island"],
        [ManaType::White, ManaType::Blue],
    );
}

/// Underground Sea: "(Island Swamp) ({T}: Add {U} or {B}.)"
#[test]
fn underground_sea_is_an_island_swamp_tapping_for_blue_or_black() {
    check_dual(
        &UNDERGROUND_SEA,
        ["Island", "Swamp"],
        [ManaType::Blue, ManaType::Black],
    );
}

/// Volcanic Island: "(Island Mountain) ({T}: Add {U} or {R}.)"
#[test]
fn volcanic_island_is_an_island_mountain_tapping_for_blue_or_red() {
    check_dual(
        &VOLCANIC_ISLAND,
        ["Island", "Mountain"],
        [ManaType::Blue, ManaType::Red],
    );
}

// ----- Painlands ------------------------------------------------------------------

/// Checks a painland: `{T}: Add {C}` hurts nobody; the coloured ability adds
/// either colour and deals 1 damage to its controller.
fn check_painland(land: &OracleId, colors: [ManaType; 2]) {
    let s = Scenario::new()
        .battlefield(P0, std::slice::from_ref(land))
        .build();
    let id = s.find_on_battlefield(P0, land).unwrap();
    let colorless = apply(
        &s,
        GameAction::activate(P0, id, 0).build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert_eq!(colorless.player(P0).mana_pool.get(ManaType::Colorless), 1);
    assert_eq!(colorless.player(P0).life, 20);
    for color in colors {
        let s = tap_for(&s, land, 1, color);
        assert_eq!(s.player(P0).mana_pool.get(color), 1);
        assert_eq!(s.player(P0).life, 19);
    }
}

/// Adarkar Wastes: "{T}: Add {C}. {T}: Add {W} or {U}. This land deals 1
/// damage to you."
#[test]
fn adarkar_wastes_hurts_only_for_colored_mana() {
    check_painland(&ADARKAR_WASTES, [ManaType::White, ManaType::Blue]);
}

/// Adarkar Wastes paying for a spell: its damage is dealt as the mana is
/// made while casting (rule 605.3b).
#[test]
fn adarkar_wastes_deals_its_damage_while_paying_for_a_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[ADARKAR_WASTES])
        .hand(P0, &[SAVANNAH_LIONS])
        .build();
    let wastes = s.find_on_battlefield(P0, &ADARKAR_WASTES).unwrap();
    let payment = Payment {
        mana_sources: vec![ManaSource::new(wastes, 1, Some(ManaType::White))],
        ..Payment::default()
    };
    let s = cast(&s, P0, &SAVANNAH_LIONS, vec![], payment);
    assert_eq!(s.stack.len(), 1);
    assert_eq!(s.player(P0).life, 19);
}

/// Battlefield Forge: "{T}: Add {C}. {T}: Add {R} or {W}. This land deals 1
/// damage to you."
#[test]
fn battlefield_forge_hurts_only_for_colored_mana() {
    check_painland(&BATTLEFIELD_FORGE, [ManaType::Red, ManaType::White]);
}

/// Brushland: "{T}: Add {C}. {T}: Add {G} or {W}. This land deals 1 damage
/// to you."
#[test]
fn brushland_hurts_only_for_colored_mana() {
    check_painland(&BRUSHLAND, [ManaType::Green, ManaType::White]);
}

/// Caves of Koilos: "{T}: Add {C}. {T}: Add {W} or {B}. This land deals 1
/// damage to you."
#[test]
fn caves_of_koilos_hurts_only_for_colored_mana() {
    check_painland(&CAVES_OF_KOILOS, [ManaType::White, ManaType::Black]);
}

/// Shivan Reef: "{T}: Add {C}. {T}: Add {U} or {R}. This land deals 1
/// damage to you."
#[test]
fn shivan_reef_hurts_only_for_colored_mana() {
    check_painland(&SHIVAN_REEF, [ManaType::Blue, ManaType::Red]);
}

/// Sulfurous Springs: "{T}: Add {C}. {T}: Add {B} or {R}. This land deals
/// 1 damage to you."
#[test]
fn sulfurous_springs_hurts_only_for_colored_mana() {
    check_painland(&SULFUROUS_SPRINGS, [ManaType::Black, ManaType::Red]);
}

/// Underground River: "{T}: Add {C}. {T}: Add {U} or {B}. This land deals
/// 1 damage to you."
#[test]
fn underground_river_hurts_only_for_colored_mana() {
    check_painland(&UNDERGROUND_RIVER, [ManaType::Blue, ManaType::Black]);
}

/// Yavimaya Coast: "{T}: Add {C}. {T}: Add {G} or {U}. This land deals 1
/// damage to you."
#[test]
fn yavimaya_coast_hurts_only_for_colored_mana() {
    check_painland(&YAVIMAYA_COAST, [ManaType::Green, ManaType::Blue]);
}

// ----- Tapped dual lands ----------------------------------------------------------

/// Checks "This land enters tapped. {T}: Add {A} or {B}.": played, it's
/// tapped; untapped on the battlefield it makes either colour.
fn check_tapped_dual(land: &OracleId, colors: [ManaType; 2]) {
    let s = Scenario::new().hand(P0, std::slice::from_ref(land)).build();
    let s = play_land(&s, P0, land);
    let id = s.find_on_battlefield(P0, land).unwrap();
    assert!(s.object(id).unwrap().tapped);
    let s = Scenario::new()
        .battlefield(P0, std::slice::from_ref(land))
        .build();
    for color in colors {
        let s = tap_for(&s, land, 1, color);
        assert_eq!(s.player(P0).mana_pool.get(color), 1);
    }
}

/// Cinder Barrens: "This land enters tapped. {T}: Add {B} or {R}."
#[test]
fn cinder_barrens_enters_tapped_and_taps_for_black_or_red() {
    check_tapped_dual(&CINDER_BARRENS, [ManaType::Black, ManaType::Red]);
}

/// Coastal Tower: "This land enters tapped. {T}: Add {W} or {U}."
#[test]
fn coastal_tower_enters_tapped_and_taps_for_white_or_blue() {
    check_tapped_dual(&COASTAL_TOWER, [ManaType::White, ManaType::Blue]);
}

/// Elfhame Palace: "This land enters tapped. {T}: Add {G} or {W}."
#[test]
fn elfhame_palace_enters_tapped_and_taps_for_green_or_white() {
    check_tapped_dual(&ELFHAME_PALACE, [ManaType::Green, ManaType::White]);
}

/// Forsaken Sanctuary: "This land enters tapped. {T}: Add {W} or {B}."
#[test]
fn forsaken_sanctuary_enters_tapped_and_taps_for_white_or_black() {
    check_tapped_dual(&FORSAKEN_SANCTUARY, [ManaType::White, ManaType::Black]);
}

/// Foul Orchard: "This land enters tapped. {T}: Add {B} or {G}."
#[test]
fn foul_orchard_enters_tapped_and_taps_for_black_or_green() {
    check_tapped_dual(&FOUL_ORCHARD, [ManaType::Black, ManaType::Green]);
}

/// Shivan Oasis: "This land enters tapped. {T}: Add {R} or {G}."
#[test]
fn shivan_oasis_enters_tapped_and_taps_for_red_or_green() {
    check_tapped_dual(&SHIVAN_OASIS, [ManaType::Red, ManaType::Green]);
}

/// Stone Quarry: "This land enters tapped. {T}: Add {R} or {W}."
#[test]
fn stone_quarry_enters_tapped_and_taps_for_red_or_white() {
    check_tapped_dual(&STONE_QUARRY, [ManaType::Red, ManaType::White]);
}

/// Submerged Boneyard: "This land enters tapped. {T}: Add {U} or {B}."
#[test]
fn submerged_boneyard_enters_tapped_and_taps_for_blue_or_black() {
    check_tapped_dual(&SUBMERGED_BONEYARD, [ManaType::Blue, ManaType::Black]);
}

/// Timber Gorge: "This land enters tapped. {T}: Add {R} or {G}."
#[test]
fn timber_gorge_enters_tapped_and_taps_for_red_or_green() {
    check_tapped_dual(&TIMBER_GORGE, [ManaType::Red, ManaType::Green]);
}

/// Tranquil Expanse: "This land enters tapped. {T}: Add {G} or {W}."
#[test]
fn tranquil_expanse_enters_tapped_and_taps_for_green_or_white() {
    check_tapped_dual(&TRANQUIL_EXPANSE, [ManaType::Green, ManaType::White]);
}

/// Urborg Volcano: "This land enters tapped. {T}: Add {B} or {R}."
#[test]
fn urborg_volcano_enters_tapped_and_taps_for_black_or_red() {
    check_tapped_dual(&URBORG_VOLCANO, [ManaType::Black, ManaType::Red]);
}

/// Woodland Stream: "This land enters tapped. {T}: Add {G} or {U}."
#[test]
fn woodland_stream_enters_tapped_and_taps_for_green_or_blue() {
    check_tapped_dual(&WOODLAND_STREAM, [ManaType::Green, ManaType::Blue]);
}

// ----- Checklands -----------------------------------------------------------------

/// Plays `land` with `others` on the battlefield; returns whether it
/// entered tapped.
fn enters_tapped_with(land: &OracleId, others: &[OracleId]) -> bool {
    let s = Scenario::new()
        .hand(P0, std::slice::from_ref(land))
        .battlefield(P0, others)
        .build();
    let s = play_land(&s, P0, land);
    let id = s.find_on_battlefield(P0, land).unwrap();
    s.object(id).unwrap().tapped
}

/// Dragonskull Summit: "This land enters tapped unless you control a Swamp
/// or a Mountain. {T}: Add {B} or {R}."
#[test]
fn dragonskull_summit_enters_untapped_with_a_swamp_or_a_mountain() {
    assert!(enters_tapped_with(&DRAGONSKULL_SUMMIT, &[FOREST]));
    assert!(!enters_tapped_with(&DRAGONSKULL_SUMMIT, &[SWAMP]));
    assert!(!enters_tapped_with(&DRAGONSKULL_SUMMIT, &[MOUNTAIN]));
    let s = Scenario::new()
        .battlefield(P0, &[DRAGONSKULL_SUMMIT])
        .build();
    let s = tap_for(&s, &DRAGONSKULL_SUMMIT, 1, ManaType::Red);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
}

/// Drowned Catacomb: "This land enters tapped unless you control an Island
/// or a Swamp. {T}: Add {U} or {B}."
#[test]
fn drowned_catacomb_enters_untapped_with_an_island_or_a_swamp() {
    assert!(enters_tapped_with(&DROWNED_CATACOMB, &[MOUNTAIN]));
    assert!(!enters_tapped_with(&DROWNED_CATACOMB, &[ISLAND]));
    assert!(!enters_tapped_with(&DROWNED_CATACOMB, &[SWAMP]));
    let s = Scenario::new().battlefield(P0, &[DROWNED_CATACOMB]).build();
    let s = tap_for(&s, &DROWNED_CATACOMB, 1, ManaType::Blue);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
}

/// Sunpetal Grove: "This land enters tapped unless you control a Forest or
/// a Plains. {T}: Add {G} or {W}."
#[test]
fn sunpetal_grove_enters_untapped_with_a_forest_or_a_plains() {
    assert!(enters_tapped_with(&SUNPETAL_GROVE, &[ISLAND]));
    assert!(!enters_tapped_with(&SUNPETAL_GROVE, &[FOREST]));
    assert!(!enters_tapped_with(&SUNPETAL_GROVE, &[PLAINS]));
    let s = Scenario::new().battlefield(P0, &[SUNPETAL_GROVE]).build();
    let s = tap_for(&s, &SUNPETAL_GROVE, 1, ManaType::White);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::White), 1);
}

// ----- Sacrifice lands ------------------------------------------------------------

/// Activates `land`'s "{T}, Sacrifice this land: Add ..." (ability
/// `ability`) and checks the mana and the sacrifice.
fn check_sac_for_two(land: &OracleId, ability: usize, mana: ManaType) {
    let s = Scenario::new()
        .battlefield(P0, std::slice::from_ref(land))
        .build();
    let id = s.find_on_battlefield(P0, land).unwrap();
    let s = apply(
        &s,
        GameAction::activate(P0, id, ability).build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert_eq!(s.player(P0).mana_pool.get(mana), 2);
    assert!(s.find_on_battlefield(P0, land).is_none());
    assert_eq!(s.player(P0).graveyard.len(), 1);
}

/// Crystal Vein: "{T}: Add {C}. {T}, Sacrifice this land: Add {C}{C}."
#[test]
fn crystal_vein_sacrifices_for_two_colorless() {
    check_sac_for_two(&CRYSTAL_VEIN, 1, ManaType::Colorless);
}

/// Dwarven Ruins: "This land enters tapped. {T}: Add {R}. {T}, Sacrifice
/// this land: Add {R}{R}."
#[test]
fn dwarven_ruins_enters_tapped_and_sacrifices_for_two_red() {
    assert!(enters_tapped_with(&DWARVEN_RUINS, &[]));
    check_sac_for_two(&DWARVEN_RUINS, 2, ManaType::Red);
}

/// Ebon Stronghold: "This land enters tapped. {T}: Add {B}. {T}, Sacrifice
/// this land: Add {B}{B}."
#[test]
fn ebon_stronghold_enters_tapped_and_sacrifices_for_two_black() {
    assert!(enters_tapped_with(&EBON_STRONGHOLD, &[]));
    check_sac_for_two(&EBON_STRONGHOLD, 2, ManaType::Black);
}

/// Svyelunite Temple: "This land enters tapped. {T}: Add {U}. {T},
/// Sacrifice this land: Add {U}{U}."
#[test]
fn svyelunite_temple_enters_tapped_and_sacrifices_for_two_blue() {
    assert!(enters_tapped_with(&SVYELUNITE_TEMPLE, &[]));
    check_sac_for_two(&SVYELUNITE_TEMPLE, 2, ManaType::Blue);
}

// ----- Storage lands --------------------------------------------------------------

fn storage() -> CounterKind {
    CounterKind::Named("storage".into())
}

/// Starts in the opponent's end step with a tapped `land` holding one
/// storage counter, and advances to P0's untap step decision.
fn storage_land_untap_decision(land: &OracleId) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .battlefield_tapped(P0, std::slice::from_ref(land))
        .counters(P0, land, storage(), 1)
        .build();
    let id = s.find_on_battlefield(P0, land).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::UntapStep { .. }))
    });
    (s, id)
}

/// Checks a storage land: it may stay tapped in the untap step, gains a
/// storage counter at upkeep only while tapped, and removes any number of
/// them for that much mana.
fn check_storage_land(land: &OracleId, mana: ManaType) {
    // Kept tapped: the upkeep trigger adds a counter.
    let (s, id) = storage_land_untap_decision(land);
    let s = choose(&s, P0, vec![]);
    assert!(s.object(id).unwrap().tapped);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.object(id).unwrap().counter(&storage()), 2);
    // Untapped: the intervening "if" fails (rule 603.4).
    let (s, id) = storage_land_untap_decision(land);
    let s = choose(&s, P0, vec![id]);
    assert!(!s.object(id).unwrap().tapped);
    assert!(s.stack.is_empty());
    assert_eq!(s.object(id).unwrap().counter(&storage()), 1);
    // The mana ability: remove two of three counters for two mana.
    let s = Scenario::new()
        .battlefield(P0, std::slice::from_ref(land))
        .counters(P0, land, storage(), 3)
        .build();
    let id = s.find_on_battlefield(P0, land).unwrap();
    let s = apply(
        &s,
        GameAction::activate(P0, id, 3)
            .mana_choice(mana)
            .x(2)
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert_eq!(s.player(P0).mana_pool.get(mana), 2);
    assert_eq!(s.object(id).unwrap().counter(&storage()), 1);
    assert!(s.object(id).unwrap().tapped);
}

/// Bottomless Vault: "This land enters tapped. You may choose not to untap
/// this land during your untap step. At the beginning of your upkeep, if
/// this land is tapped, put a storage counter on it. {T}, Remove any number
/// of storage counters from this land: Add {B} for each storage counter
/// removed this way."
#[test]
fn bottomless_vault_stores_black_mana() {
    assert!(enters_tapped_with(&BOTTOMLESS_VAULT, &[]));
    check_storage_land(&BOTTOMLESS_VAULT, ManaType::Black);
}

/// Dwarven Hold: the same storage land for {R}.
#[test]
fn dwarven_hold_stores_red_mana() {
    assert!(enters_tapped_with(&DWARVEN_HOLD, &[]));
    check_storage_land(&DWARVEN_HOLD, ManaType::Red);
}

// ----- Manlands -------------------------------------------------------------------

/// Activates `land`'s animation ability (paid from the pool) and resolves it.
fn animate(land: &OracleId, pay: ManaType) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .battlefield(P0, std::slice::from_ref(land))
        .mana(P0, pay, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let id = s.find_on_battlefield(P0, land).unwrap();
    let index = ability_index(&s, id, "This land becomes");
    let s = activate(&s, P0, id, index, vec![], Payment::from_pool()).unwrap();
    (resolve_top(&s), id)
}

/// Faerie Conclave: "This land enters tapped. {T}: Add {U}. {1}{U}: This
/// land becomes a 2/1 blue Faerie creature with flying until end of turn.
/// It's still a land."
#[test]
fn faerie_conclave_becomes_a_flying_faerie() {
    assert!(enters_tapped_with(&FAERIE_CONCLAVE, &[]));
    let (s, id) = animate(&FAERIE_CONCLAVE, ManaType::Blue);
    let c = s.characteristics(id).unwrap();
    assert!(c.types.contains(&CardType::Creature) && c.types.contains(&CardType::Land));
    assert!(c.has_subtype("Faerie"));
    assert_eq!(c.colors, vec![Color::Blue]);
    assert!(s.has_keyword(id, Keyword::Flying));
    assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(1)));
}

/// Forbidding Watchtower: "This land enters tapped. {T}: Add {W}. {1}{W}:
/// This land becomes a 1/5 white Soldier creature until end of turn. It's
/// still a land."
#[test]
fn forbidding_watchtower_becomes_a_soldier() {
    assert!(enters_tapped_with(&FORBIDDING_WATCHTOWER, &[]));
    let (s, id) = animate(&FORBIDDING_WATCHTOWER, ManaType::White);
    let c = s.characteristics(id).unwrap();
    assert!(c.types.contains(&CardType::Creature) && c.types.contains(&CardType::Land));
    assert!(c.has_subtype("Soldier"));
    assert_eq!(c.colors, vec![Color::White]);
    assert_eq!((s.power(id), s.toughness(id)), (Some(1), Some(5)));
}

/// Treetop Village: "This land enters tapped. {T}: Add {G}. {1}{G}: This
/// land becomes a 3/3 green Ape creature with trample until end of turn.
/// It's still a land."
#[test]
fn treetop_village_becomes_a_trampling_ape() {
    assert!(enters_tapped_with(&TREETOP_VILLAGE, &[]));
    let (s, id) = animate(&TREETOP_VILLAGE, ManaType::Green);
    let c = s.characteristics(id).unwrap();
    assert!(c.types.contains(&CardType::Creature) && c.types.contains(&CardType::Land));
    assert!(c.has_subtype("Ape"));
    assert_eq!(c.colors, vec![Color::Green]);
    assert!(s.has_keyword(id, Keyword::Trample));
    assert_eq!((s.power(id), s.toughness(id)), (Some(3), Some(3)));
}

/// Spawning Pool: "This land enters tapped. {T}: Add {B}. {1}{B}: This land
/// becomes a 1/1 black Skeleton creature with "{B}: Regenerate this
/// creature" until end of turn. It's still a land." — the Skeleton
/// regenerates from Lightning Bolt.
#[test]
fn spawning_pool_becomes_a_regenerating_skeleton() {
    assert!(enters_tapped_with(&SPAWNING_POOL, &[]));
    let s = Scenario::new()
        .battlefield(P0, &[SPAWNING_POOL, SWAMP, SWAMP, SWAMP, MOUNTAIN])
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let pool = s.find_on_battlefield(P0, &SPAWNING_POOL).unwrap();
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let index = ability_index(&s, pool, "This land becomes");
    let s =
        resolve_top(&activate(&s, P0, pool, index, vec![], Payment::tap(&swamps[..2])).unwrap());
    let c = s.characteristics(pool).unwrap();
    assert!(c.types.contains(&CardType::Creature) && c.types.contains(&CardType::Land));
    assert!(c.has_subtype("Skeleton"));
    assert_eq!(c.colors, vec![Color::Black]);
    assert_eq!((s.power(pool), s.toughness(pool)), (Some(1), Some(1)));
    // The animation's own text quotes the granted ability: look it up by
    // its exact text.
    let index = s
        .abilities_of(pool)
        .iter()
        .position(|a| {
            matches!(a, Ability::Activated(a)
                if a.text.as_deref() == Some("{B}: Regenerate this creature"))
        })
        .unwrap();
    let s =
        resolve_top(&activate(&s, P0, pool, index, vec![], Payment::tap(&swamps[2..])).unwrap());
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(pool)],
        Payment::tap(&[mountain]),
    ));
    let pool = s.find_on_battlefield(P0, &SPAWNING_POOL).unwrap();
    assert!(s.object(pool).unwrap().tapped, "regenerated");
}

// ----- Field of the Dead ----------------------------------------------------------

fn zombies(s: &GameState) -> usize {
    s.permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Zombie Token")
        .count()
}

/// Field of the Dead: "Whenever this land or another land you control
/// enters, if you control seven or more lands with different names, create
/// a 2/2 black Zombie creature token." — Field itself entering as the
/// seventh name triggers it.
#[test]
fn field_of_the_dead_makes_a_zombie_with_seven_land_names() {
    let s = Scenario::new()
        .hand(P0, &[FIELD_OF_THE_DEAD])
        .battlefield(P0, &[FOREST, ISLAND, SWAMP, MOUNTAIN, PLAINS, BADLANDS])
        .build();
    let s = play_land(&s, P0, &FIELD_OF_THE_DEAD);
    let field = s.find_on_battlefield(P0, &FIELD_OF_THE_DEAD).unwrap();
    assert!(s.object(field).unwrap().tapped);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(zombies(&s), 1);
}

/// Field of the Dead: another land entering with only five names among
/// your lands makes nothing.
#[test]
fn field_of_the_dead_needs_seven_different_names() {
    let s = Scenario::new()
        .hand(P0, &[FOREST])
        .battlefield(
            P0,
            &[FIELD_OF_THE_DEAD, FOREST, ISLAND, SWAMP, MOUNTAIN, FOREST],
        )
        .build();
    let s = play_land(&s, P0, &FOREST);
    assert!(s.stack.is_empty());
    assert_eq!(zombies(&s), 0);
}

// ----- Colourless utility lands ---------------------------------------------------

/// Animal Sanctuary: "{2}, {T}: Put a +1/+1 counter on target Bird, Cat,
/// Dog, Goat, Ox, or Snake." — a Cat can be targeted, a Bear can't.
#[test]
fn animal_sanctuary_grows_a_cat_but_not_a_bear() {
    let s = Scenario::new()
        .battlefield(P0, &[ANIMAL_SANCTUARY, SAVANNAH_LIONS, BEAR_CUB])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let sanctuary = s.find_on_battlefield(P0, &ANIMAL_SANCTUARY).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let index = ability_index(&s, sanctuary, "+1/+1 counter");
    let target = |t| vec![Target::Object(t)];
    assert!(activate(&s, P0, sanctuary, index, target(bear), Payment::from_pool()).is_err());
    let s = activate(
        &s,
        P0,
        sanctuary,
        index,
        target(lions),
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.power(lions), Some(3));
}

/// Buried Ruin: "{2}, {T}, Sacrifice this land: Return target artifact
/// card from your graveyard to your hand."
#[test]
fn buried_ruin_returns_an_artifact_card() {
    let s = Scenario::new()
        .battlefield(P0, &[BURIED_RUIN])
        .graveyard(P0, &[GILDED_LOTUS])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let ruin = s.find_on_battlefield(P0, &BURIED_RUIN).unwrap();
    let lotus = s.player(P0).graveyard[0];
    let index = ability_index(&s, ruin, "Return target artifact");
    let s = activate(
        &s,
        P0,
        ruin,
        index,
        vec![Target::Object(lotus)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &GILDED_LOTUS).is_some());
    assert!(s.find_on_battlefield(P0, &BURIED_RUIN).is_none());
}

/// Encroaching Wastes: "{4}, {T}, Sacrifice this land: Destroy target
/// nonbasic land." — a basic land can't be targeted.
#[test]
fn encroaching_wastes_destroys_a_nonbasic_land() {
    let s = Scenario::new()
        .battlefield(P0, &[ENCROACHING_WASTES])
        .battlefield(P1, &[BADLANDS, FOREST])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let wastes = s.find_on_battlefield(P0, &ENCROACHING_WASTES).unwrap();
    let badlands = s.find_on_battlefield(P1, &BADLANDS).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let index = ability_index(&s, wastes, "Destroy target nonbasic");
    let target = |t| vec![Target::Object(t)];
    assert!(activate(&s, P0, wastes, index, target(forest), Payment::from_pool()).is_err());
    let s = activate(
        &s,
        P0,
        wastes,
        index,
        target(badlands),
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &BADLANDS).is_none());
    assert!(s.find_on_battlefield(P0, &ENCROACHING_WASTES).is_none());
}

/// Strip Mine: "{T}: Add {C}. {T}, Sacrifice this land: Destroy target
/// land." — a basic land too.
#[test]
fn strip_mine_destroys_a_basic_land() {
    let s = Scenario::new()
        .battlefield(P0, &[STRIP_MINE])
        .battlefield(P1, &[FOREST])
        .build();
    let mine = s.find_on_battlefield(P0, &STRIP_MINE).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let colorless = apply(
        &s,
        GameAction::activate(P0, mine, 0).build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert_eq!(colorless.player(P0).mana_pool.get(ManaType::Colorless), 1);
    let index = ability_index(&s, mine, "Destroy target land");
    let s = activate(
        &s,
        P0,
        mine,
        index,
        vec![Target::Object(forest)],
        Payment::default(),
    )
    .unwrap();
    assert!(s.find_on_battlefield(P0, &STRIP_MINE).is_none());
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &FOREST).is_none());
}

/// Shimmering Grotto: "{T}: Add {C}. {1}, {T}: Add one mana of any color."
#[test]
fn shimmering_grotto_filters_one_mana_into_any_color() {
    let s = Scenario::new()
        .battlefield(P0, &[SHIMMERING_GROTTO])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let grotto = s.find_on_battlefield(P0, &SHIMMERING_GROTTO).unwrap();
    let s = activate_for_mana(&s, P0, grotto, 1, Payment::from_pool(), ManaType::Green).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 1);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 0);
}

/// Sliver Hive: "{T}: Add one mana of any color. Spend this mana only to
/// cast a Sliver spell." — it pays for Blur Sliver, not for Savannah Lions.
#[test]
fn sliver_hive_mana_casts_only_slivers() {
    let s = Scenario::new()
        .battlefield(P0, &[SLIVER_HIVE, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[BLUR_SLIVER, SAVANNAH_LIONS])
        .build();
    let hive = s.find_on_battlefield(P0, &SLIVER_HIVE).unwrap();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let hive_for = |color| ManaSource::new(hive, 1, Some(color));
    let lions = s.find_in_hand(P0, &SAVANNAH_LIONS).unwrap();
    let lions_payment = Payment {
        mana_sources: vec![hive_for(ManaType::White)],
        ..Payment::default()
    };
    assert!(
        apply(
            &s,
            GameAction::cast(P0, lions).payment(lions_payment).build(),
            &ApplyFlags::NONE,
        )
        .is_err()
    );
    let mut payment = Payment::tap(&mountains);
    payment.mana_sources.push(hive_for(ManaType::Red));
    let s = cast(&s, P0, &BLUR_SLIVER, vec![], payment);
    assert_eq!(s.stack.len(), 1);
}

/// Sliver Hive: "{5}, {T}: Create a 1/1 colorless Sliver creature token.
/// Activate only if you control a Sliver."
#[test]
fn sliver_hive_makes_a_sliver_only_with_a_sliver() {
    let slivers = |s: &GameState| {
        s.permanents()
            .filter(|o| o.controller == P0 && o.card.name == "Sliver Token")
            .count()
    };
    let without = Scenario::new()
        .battlefield(P0, &[SLIVER_HIVE])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let hive = without.find_on_battlefield(P0, &SLIVER_HIVE).unwrap();
    let index = ability_index(&without, hive, "Create a 1/1");
    assert!(activate(&without, P0, hive, index, vec![], Payment::from_pool()).is_err());
    let s = Scenario::new()
        .battlefield(P0, &[SLIVER_HIVE, BATTLE_SLIVER])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let hive = s.find_on_battlefield(P0, &SLIVER_HIVE).unwrap();
    let s = resolve_top(&activate(&s, P0, hive, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(slivers(&s), 1);
}

// ----- Urza's lands ---------------------------------------------------------------

/// Taps `land` (its only ability) with `others` beside it and returns the
/// colorless mana made.
fn urza_mana(land: &OracleId, others: &[OracleId]) -> u32 {
    let s = Scenario::new()
        .battlefield(P0, std::slice::from_ref(land))
        .battlefield(P0, others)
        .build();
    let id = s.find_on_battlefield(P0, land).unwrap();
    let s = apply(
        &s,
        GameAction::activate(P0, id, 0).build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    s.player(P0).mana_pool.get(ManaType::Colorless)
}

/// Urza's Mine: "{T}: Add {C}. If you control an Urza's Power-Plant and an
/// Urza's Tower, add {C}{C} instead."
#[test]
fn urzas_mine_makes_two_with_the_tron() {
    let s = Scenario::new().battlefield(P0, &[URZAS_MINE]).build();
    let id = s.find_on_battlefield(P0, &URZAS_MINE).unwrap();
    let c = s.characteristics(id).unwrap();
    assert!(c.has_subtype("Urza's") && c.has_subtype("Mine"));
    assert_eq!(urza_mana(&URZAS_MINE, &[URZAS_POWER_PLANT]), 1);
    assert_eq!(urza_mana(&URZAS_MINE, &[URZAS_POWER_PLANT, URZAS_TOWER]), 2);
}

/// Urza's Power Plant: "{T}: Add {C}. If you control an Urza's Mine and an
/// Urza's Tower, add {C}{C} instead."
#[test]
fn urzas_power_plant_makes_two_with_the_tron() {
    assert_eq!(urza_mana(&URZAS_POWER_PLANT, &[URZAS_TOWER]), 1);
    assert_eq!(urza_mana(&URZAS_POWER_PLANT, &[URZAS_MINE, URZAS_TOWER]), 2);
}

/// Urza's Tower: "{T}: Add {C}. If you control an Urza's Mine and an Urza's
/// Power-Plant, add {C}{C}{C} instead."
#[test]
fn urzas_tower_makes_three_with_the_tron() {
    assert_eq!(urza_mana(&URZAS_TOWER, &[URZAS_MINE]), 1);
    assert_eq!(urza_mana(&URZAS_TOWER, &[URZAS_MINE, URZAS_POWER_PLANT]), 3);
}

/// Darksteel Citadel: "Indestructible. {T}: Add {C}." — an artifact land
/// that survives "destroy target artifact".
#[test]
fn darksteel_citadel_is_an_indestructible_artifact_land() {
    let s = Scenario::new()
        .battlefield(P0, &[DARKSTEEL_CITADEL, BUDDING_INSURGENT])
        .build();
    let citadel = s.find_on_battlefield(P0, &DARKSTEEL_CITADEL).unwrap();
    let c = s.characteristics(citadel).unwrap();
    assert!(c.types.contains(&CardType::Artifact) && c.types.contains(&CardType::Land));
    let insurgent = s.find_on_battlefield(P0, &BUDDING_INSURGENT).unwrap();
    let index = ability_index(&s, insurgent, "Destroy target artifact");
    let s = activate(
        &s,
        P0,
        insurgent,
        index,
        vec![Target::Object(citadel)],
        Payment::default(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &DARKSTEEL_CITADEL).is_some());
    let s = apply(
        &s,
        GameAction::activate(P0, citadel, 1).build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 1);
}

// ----- City of Brass --------------------------------------------------------------

/// City of Brass: "Whenever this land becomes tapped, it deals 1 damage to
/// you. {T}: Add one mana of any color."
#[test]
fn city_of_brass_hurts_when_tapped_for_mana() {
    let s = Scenario::new().battlefield(P0, &[CITY_OF_BRASS]).build();
    let s = tap_for(&s, &CITY_OF_BRASS, 1, ManaType::Blue);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 19);
}

// ----- Fabled Passage -------------------------------------------------------------

/// Sacrifices Fabled Passage alongside `others`, fetches the Forest in the
/// library and returns whether it ended up tapped.
fn fabled_passage_fetches_tapped(others: &[OracleId]) -> bool {
    let s = Scenario::new()
        .battlefield(P0, &[FABLED_PASSAGE])
        .battlefield(P0, others)
        .library(P0, &[FOREST, SAVANNAH_LIONS])
        .build();
    let passage = s.find_on_battlefield(P0, &FABLED_PASSAGE).unwrap();
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = activate(&s, P0, passage, 0, vec![], Payment::default()).unwrap();
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_on_battlefield(P0, &FABLED_PASSAGE).is_none());
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    s.object(forest).unwrap().tapped
}

/// Fabled Passage: "{T}, Sacrifice this land: Search your library for a
/// basic land card, put it onto the battlefield tapped, then shuffle. Then
/// if you control four or more lands, untap that land."
#[test]
fn fabled_passage_untaps_the_land_with_four_lands() {
    assert!(fabled_passage_fetches_tapped(&[MOUNTAIN, ISLAND]));
    assert!(!fabled_passage_fetches_tapped(&[MOUNTAIN, ISLAND, SWAMP]));
}

// ----- More original dual lands ---------------------------------------------------

/// Plateau: "(Mountain Plains) ({T}: Add {R} or {W}.)"
#[test]
fn plateau_is_a_mountain_plains_tapping_for_red_or_white() {
    let s = Scenario::new().battlefield(P0, &[PLATEAU]).build();
    let id = s.find_on_battlefield(P0, &PLATEAU).unwrap();
    let c = s.characteristics(id).unwrap();
    assert!(c.has_subtype("Mountain") && c.has_subtype("Plains"));
    let white = tap_for(&s, &PLATEAU, 0, ManaType::White);
    assert_eq!(white.player(P0).mana_pool.get(ManaType::White), 1);
    let red = tap_for(&s, &PLATEAU, 0, ManaType::Red);
    assert_eq!(red.player(P0).mana_pool.get(ManaType::Red), 1);
}

/// Savannah: "(Forest Plains) ({T}: Add {G} or {W}.)"
#[test]
fn savannah_is_a_forest_plains_tapping_for_green_or_white() {
    let s = Scenario::new().battlefield(P0, &[SAVANNAH]).build();
    let id = s.find_on_battlefield(P0, &SAVANNAH).unwrap();
    let c = s.characteristics(id).unwrap();
    assert!(c.has_subtype("Forest") && c.has_subtype("Plains"));
    let green = tap_for(&s, &SAVANNAH, 0, ManaType::Green);
    assert_eq!(green.player(P0).mana_pool.get(ManaType::Green), 1);
    let white = tap_for(&s, &SAVANNAH, 0, ManaType::White);
    assert_eq!(white.player(P0).mana_pool.get(ManaType::White), 1);
}

// ----- More painlands -------------------------------------------------------------

/// Karplusan Forest: "{T}: Add {C}. {T}: Add {R} or {G}. This land deals 1
/// damage to you."
#[test]
fn karplusan_forest_hurts_only_for_colored_mana() {
    check_painland(&KARPLUSAN_FOREST, [ManaType::Red, ManaType::Green]);
}

/// Llanowar Wastes: "{T}: Add {C}. {T}: Add {B} or {G}. This land deals 1
/// damage to you."
#[test]
fn llanowar_wastes_hurts_only_for_colored_mana() {
    check_painland(&LLANOWAR_WASTES, [ManaType::Black, ManaType::Green]);
}

// ----- More tapped dual lands -----------------------------------------------------

/// Highland Lake: "This land enters tapped. {T}: Add {U} or {R}."
#[test]
fn highland_lake_enters_tapped_and_taps_for_blue_or_red() {
    check_tapped_dual(&HIGHLAND_LAKE, [ManaType::Blue, ManaType::Red]);
}

/// Meandering River: "This land enters tapped. {T}: Add {W} or {U}."
#[test]
fn meandering_river_enters_tapped_and_taps_for_white_or_blue() {
    check_tapped_dual(&MEANDERING_RIVER, [ManaType::White, ManaType::Blue]);
}

/// Salt Marsh: "This land enters tapped. {T}: Add {U} or {B}."
#[test]
fn salt_marsh_enters_tapped_and_taps_for_blue_or_black() {
    check_tapped_dual(&SALT_MARSH, [ManaType::Blue, ManaType::Black]);
}

// ----- More checklands ------------------------------------------------------------

/// Glacial Fortress: "This land enters tapped unless you control a Plains
/// or an Island. {T}: Add {W} or {U}."
#[test]
fn glacial_fortress_enters_untapped_with_a_plains_or_an_island() {
    assert!(enters_tapped_with(&GLACIAL_FORTRESS, &[MOUNTAIN]));
    assert!(!enters_tapped_with(&GLACIAL_FORTRESS, &[PLAINS]));
    assert!(!enters_tapped_with(&GLACIAL_FORTRESS, &[ISLAND]));
    let s = Scenario::new().battlefield(P0, &[GLACIAL_FORTRESS]).build();
    let s = tap_for(&s, &GLACIAL_FORTRESS, 1, ManaType::White);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::White), 1);
}

/// Rootbound Crag: "This land enters tapped unless you control a Mountain
/// or a Forest. {T}: Add {R} or {G}."
#[test]
fn rootbound_crag_enters_untapped_with_a_mountain_or_a_forest() {
    assert!(enters_tapped_with(&ROOTBOUND_CRAG, &[ISLAND]));
    assert!(!enters_tapped_with(&ROOTBOUND_CRAG, &[MOUNTAIN]));
    assert!(!enters_tapped_with(&ROOTBOUND_CRAG, &[FOREST]));
    let s = Scenario::new().battlefield(P0, &[ROOTBOUND_CRAG]).build();
    let s = tap_for(&s, &ROOTBOUND_CRAG, 1, ManaType::Green);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 1);
}

/// "Unless you control a Mountain or a Forest": an opponent's Mountain
/// doesn't count, for Rootbound Crag and the other checklands.
#[test]
fn checklands_ignore_an_opponents_lands() {
    for (land, theirs) in [
        (ROOTBOUND_CRAG, MOUNTAIN),
        (GLACIAL_FORTRESS, PLAINS),
        (SUNPETAL_GROVE, FOREST),
        (DRAGONSKULL_SUMMIT, SWAMP),
    ] {
        let s = Scenario::new()
            .hand(P0, std::slice::from_ref(&land))
            .battlefield(P1, &[theirs])
            .build();
        let s = play_land(&s, P0, &land);
        let id = s.find_on_battlefield(P0, &land).unwrap();
        assert!(s.object(id).unwrap().tapped, "{land:?} enters tapped");
    }
}

// ----- More sacrifice lands -------------------------------------------------------

/// Havenwood Battleground: "This land enters tapped. {T}: Add {G}. {T},
/// Sacrifice this land: Add {G}{G}."
#[test]
fn havenwood_battleground_enters_tapped_and_sacrifices_for_two_green() {
    assert!(enters_tapped_with(&HAVENWOOD_BATTLEGROUND, &[]));
    check_sac_for_two(&HAVENWOOD_BATTLEGROUND, 2, ManaType::Green);
}

/// Ruins of Trokair: "This land enters tapped. {T}: Add {W}. {T},
/// Sacrifice this land: Add {W}{W}."
#[test]
fn ruins_of_trokair_enters_tapped_and_sacrifices_for_two_white() {
    assert!(enters_tapped_with(&RUINS_OF_TROKAIR, &[]));
    check_sac_for_two(&RUINS_OF_TROKAIR, 2, ManaType::White);
}

// ----- More storage lands ---------------------------------------------------------

/// Hollow Trees: the storage land for {G}.
#[test]
fn hollow_trees_stores_green_mana() {
    assert!(enters_tapped_with(&HOLLOW_TREES, &[]));
    check_storage_land(&HOLLOW_TREES, ManaType::Green);
}

/// Icatian Store: the storage land for {W}.
#[test]
fn icatian_store_stores_white_mana() {
    assert!(enters_tapped_with(&ICATIAN_STORE, &[]));
    check_storage_land(&ICATIAN_STORE, ManaType::White);
}

/// Sand Silos: the storage land for {U}.
#[test]
fn sand_silos_stores_blue_mana() {
    assert!(enters_tapped_with(&SAND_SILOS, &[]));
    check_storage_land(&SAND_SILOS, ManaType::Blue);
}

// ----- More manlands --------------------------------------------------------------

/// Ghitu Encampment: "This land enters tapped. {T}: Add {R}. {1}{R}: This
/// land becomes a 2/1 red Warrior creature with first strike until end of
/// turn. It's still a land."
#[test]
fn ghitu_encampment_becomes_a_first_striking_warrior() {
    assert!(enters_tapped_with(&GHITU_ENCAMPMENT, &[]));
    let (s, id) = animate(&GHITU_ENCAMPMENT, ManaType::Red);
    let c = s.characteristics(id).unwrap();
    assert!(c.types.contains(&CardType::Creature) && c.types.contains(&CardType::Land));
    assert!(c.has_subtype("Warrior"));
    assert_eq!(c.colors, vec![Color::Red]);
    assert!(s.has_keyword(id, Keyword::FirstStrike));
    assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(1)));
}

/// Mishra's Factory: "{1}: This land becomes a 2/2 Assembly-Worker artifact
/// creature until end of turn. It's still a land. {T}: Target
/// Assembly-Worker creature gets +1/+1 until end of turn." — it can pump
/// itself.
#[test]
fn mishras_factory_becomes_an_assembly_worker_and_pumps_it() {
    let (s, id) = animate(&MISHRAS_FACTORY, ManaType::Colorless);
    let c = s.characteristics(id).unwrap();
    assert!(c.types.contains(&CardType::Artifact));
    assert!(c.types.contains(&CardType::Creature) && c.types.contains(&CardType::Land));
    assert!(c.has_subtype("Assembly-Worker"));
    assert!(c.colors.is_empty());
    assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(2)));
    let pump = ability_index(&s, id, "Target Assembly-Worker");
    let s = activate(
        &s,
        P0,
        id,
        pump,
        vec![Target::Object(id)],
        Payment::default(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.object(id).unwrap().tapped);
    assert_eq!((s.power(id), s.toughness(id)), (Some(3), Some(3)));
}

/// Mishra's Factory's pump needs an Assembly-Worker creature: a land that
/// isn't animated can't be its target.
#[test]
fn mishras_factory_cant_pump_a_non_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[MISHRAS_FACTORY, BEAR_CUB])
        .build();
    let id = s.find_on_battlefield(P0, &MISHRAS_FACTORY).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let pump = ability_index(&s, id, "Target Assembly-Worker");
    for target in [id, bear] {
        assert!(
            activate(
                &s,
                P0,
                id,
                pump,
                vec![Target::Object(target)],
                Payment::default()
            )
            .is_err()
        );
    }
}

/// Mutavault: "{T}: Add {C}. {1}: This land becomes a 2/2 creature with all
/// creature types until end of turn. It's still a land."
#[test]
fn mutavault_becomes_a_creature_of_every_type() {
    let (s, id) = animate(&MUTAVAULT, ManaType::Colorless);
    let c = s.characteristics(id).unwrap();
    assert!(c.types.contains(&CardType::Creature) && c.types.contains(&CardType::Land));
    assert!(c.has_subtype("Goblin") && c.has_subtype("Sliver"));
    assert!(c.colors.is_empty());
    assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(2)));
}

// ----- Token-making lands ---------------------------------------------------------

fn tokens_named(s: &GameState, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == P0 && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

/// Activates `land`'s sacrifice ability (found by `fragment`), paid from a
/// pool of `mana`, and resolves it.
fn sacrifice_for_tokens(
    land: &OracleId,
    fragment: &str,
    mana: &[(ManaType, u32)],
    counters: u32,
) -> GameState {
    let mut scenario = Scenario::new().battlefield(P0, std::slice::from_ref(land));
    for (kind, n) in mana {
        scenario = scenario.mana(P0, *kind, *n);
    }
    if counters > 0 {
        scenario = scenario.counters(P0, land, CounterKind::Named("pressure".into()), counters);
    }
    let s = scenario.build();
    let id = s.find_on_battlefield(P0, land).unwrap();
    let index = ability_index(&s, id, fragment);
    let s = activate(&s, P0, id, index, vec![], Payment::from_pool()).unwrap();
    assert!(s.find_on_battlefield(P0, land).is_none());
    resolve_top(&s)
}

/// Foundry of the Consuls: "{T}: Add {C}. {5}, {T}, Sacrifice this land:
/// Create two 1/1 colorless Thopter artifact creature tokens with flying."
#[test]
fn foundry_of_the_consuls_makes_two_thopters() {
    let s = sacrifice_for_tokens(
        &FOUNDRY_OF_THE_CONSULS,
        "Create two",
        &[(ManaType::Colorless, 5)],
        0,
    );
    let thopters = tokens_named(&s, "Thopter Token");
    assert_eq!(thopters.len(), 2);
    for t in thopters {
        assert!(s.has_keyword(t, Keyword::Flying));
        assert_eq!((s.power(t), s.toughness(t)), (Some(1), Some(1)));
    }
}

/// Gargoyle Castle: "{T}: Add {C}. {5}, {T}, Sacrifice this land: Create a
/// 3/4 colorless Gargoyle artifact creature token with flying."
#[test]
fn gargoyle_castle_makes_a_gargoyle() {
    let s = sacrifice_for_tokens(
        &GARGOYLE_CASTLE,
        "Create a 3/4",
        &[(ManaType::Colorless, 5)],
        0,
    );
    let gargoyles = tokens_named(&s, "Gargoyle Token");
    assert_eq!(gargoyles.len(), 1);
    let g = gargoyles[0];
    assert!(s.has_keyword(g, Keyword::Flying));
    assert!(
        s.characteristics(g)
            .unwrap()
            .types
            .contains(&CardType::Artifact)
    );
    assert_eq!((s.power(g), s.toughness(g)), (Some(3), Some(4)));
}

/// Hellion Crucible: "{1}{R}, {T}: Put a pressure counter on this land."
#[test]
fn hellion_crucible_builds_pressure() {
    let s = Scenario::new()
        .battlefield(P0, &[HELLION_CRUCIBLE])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let id = s.find_on_battlefield(P0, &HELLION_CRUCIBLE).unwrap();
    let index = ability_index(&s, id, "Put a pressure counter");
    let s = activate(&s, P0, id, index, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    let pressure = CounterKind::Named("pressure".into());
    assert_eq!(s.object(id).unwrap().counter(&pressure), 1);
    assert!(s.object(id).unwrap().tapped);
}

/// Hellion Crucible: "{1}{R}, {T}, Remove two pressure counters from this
/// land and sacrifice it: Create a 4/4 red Hellion creature token with
/// haste." — and it can't be activated with one counter.
#[test]
fn hellion_crucible_releases_a_hasty_hellion() {
    let s = sacrifice_for_tokens(
        &HELLION_CRUCIBLE,
        "Remove two pressure",
        &[(ManaType::Red, 1), (ManaType::Colorless, 1)],
        2,
    );
    let hellions = tokens_named(&s, "Hellion Token");
    assert_eq!(hellions.len(), 1);
    let h = hellions[0];
    assert!(s.has_keyword(h, Keyword::Haste));
    assert_eq!(s.characteristics(h).unwrap().colors, vec![Color::Red]);
    assert_eq!((s.power(h), s.toughness(h)), (Some(4), Some(4)));

    let s = Scenario::new()
        .battlefield(P0, &[HELLION_CRUCIBLE])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .counters(
            P0,
            &HELLION_CRUCIBLE,
            CounterKind::Named("pressure".into()),
            1,
        )
        .build();
    let id = s.find_on_battlefield(P0, &HELLION_CRUCIBLE).unwrap();
    let index = ability_index(&s, id, "Remove two pressure");
    assert!(activate(&s, P0, id, index, vec![], Payment::from_pool()).is_err());
}

// ----- Lotus Field ----------------------------------------------------------------

/// Lotus Field: "Hexproof. This land enters tapped. When this land enters,
/// sacrifice two lands. {T}: Add three mana of any one color." — it may
/// sacrifice other lands and keep itself.
#[test]
fn lotus_field_sacrifices_two_lands_as_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[LOTUS_FIELD])
        .battlefield(P0, &[FOREST, MOUNTAIN, ISLAND])
        .build();
    let s = play_land(&s, P0, &LOTUS_FIELD);
    let field = s.find_on_battlefield(P0, &LOTUS_FIELD).unwrap();
    assert!(s.object(field).unwrap().tapped);
    assert!(s.has_keyword(field, Keyword::Hexproof));
    let s = resolve_top(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Sacrifice { .. },
            ..
        })
    ));
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = choose(&s, P0, vec![forest, mountain]);
    assert!(s.find_on_battlefield(P0, &FOREST).is_none());
    assert!(s.find_on_battlefield(P0, &MOUNTAIN).is_none());
    assert!(s.find_on_battlefield(P0, &ISLAND).is_some());
    assert!(s.find_on_battlefield(P0, &LOTUS_FIELD).is_some());
}

/// Lotus Field taps for three mana of one colour.
#[test]
fn lotus_field_taps_for_three_of_one_color() {
    let s = Scenario::new().battlefield(P0, &[LOTUS_FIELD]).build();
    let s = tap_for(&s, &LOTUS_FIELD, 3, ManaType::Black);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Black), 3);
}

// ----- Rupture Spire --------------------------------------------------------------

/// Rupture Spire: "This land enters tapped. When this land enters,
/// sacrifice it unless you pay {1}. {T}: Add one mana of any color."
#[test]
fn rupture_spire_is_sacrificed_unless_you_pay_one() {
    let s = Scenario::new()
        .hand(P0, &[RUPTURE_SPIRE])
        .battlefield(P0, &[MOUNTAIN])
        .build();
    let s = play_land(&s, P0, &RUPTURE_SPIRE);
    let spire = s.find_on_battlefield(P0, &RUPTURE_SPIRE).unwrap();
    assert!(s.object(spire).unwrap().tapped);
    let s = resolve_top(&s);
    let declined = pay(&s, P0, None);
    assert!(declined.find_on_battlefield(P0, &RUPTURE_SPIRE).is_none());
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let paid = pay(&s, P0, Some(Payment::tap(&[mountain])));
    assert!(paid.find_on_battlefield(P0, &RUPTURE_SPIRE).is_some());

    let s = Scenario::new().battlefield(P0, &[RUPTURE_SPIRE]).build();
    let s = tap_for(&s, &RUPTURE_SPIRE, 2, ManaType::Green);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 1);
}

// ----- Radiant Fountain and Reliquary Tower ---------------------------------------

/// Radiant Fountain: "When this land enters, you gain 2 life. {T}: Add {C}."
#[test]
fn radiant_fountain_gains_two_life() {
    let s = Scenario::new().hand(P0, &[RADIANT_FOUNTAIN]).build();
    let s = resolve_top(&play_land(&s, P0, &RADIANT_FOUNTAIN));
    assert_eq!(s.player(P0).life, 22);
    let s = tap_for(&s, &RADIANT_FOUNTAIN, 1, ManaType::Colorless);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 1);
}

/// Reliquary Tower: "You have no maximum hand size. {T}: Add {C}."
#[test]
fn reliquary_tower_removes_your_maximum_hand_size() {
    let s = Scenario::new().battlefield(P0, &[RELIQUARY_TOWER]).build();
    assert_eq!(s.max_hand_size(P0), None);
    assert_eq!(s.max_hand_size(P1), Some(7));
}

// ----- Combat lands ---------------------------------------------------------------

/// P1 attacks P0 with `attackers`; P0 has `lands` and `mana` and priority
/// in the declare attackers step.
fn opponent_attacks(
    attackers: &[OracleId],
    lands: &[OracleId],
    mana: u32,
) -> (GameState, Vec<ObjectId>) {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .battlefield(P1, attackers)
        .battlefield(P0, lands)
        .mana(P0, ManaType::Colorless, mana)
        .build();
    let ids: Vec<ObjectId> = attackers
        .iter()
        .map(|a| s.find_on_battlefield(P1, a).unwrap())
        .collect();
    let s = attack(&s, P1, &ids, P0);
    let s = act(&s, GameAction::pass(P1));
    assert_eq!(s.priority, Some(P0));
    (s, ids)
}

/// Mystifying Maze: "{4}, {T}: Exile target attacking creature an opponent
/// controls. At the beginning of the next end step, return it to the
/// battlefield tapped under its owner's control."
#[test]
fn mystifying_maze_exiles_an_attacker_until_the_end_step() {
    let (s, ids) = opponent_attacks(&[BEAR_CUB], &[MYSTIFYING_MAZE], 4);
    let maze = s.find_on_battlefield(P0, &MYSTIFYING_MAZE).unwrap();
    let index = ability_index(&s, maze, "Exile target attacking");
    let s = activate(
        &s,
        P0,
        maze,
        index,
        vec![Target::Object(ids[0])],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    exiled(&s, &BEAR_CUB);
    let s = advance_until(&s, |s| s.find_on_battlefield(P1, &BEAR_CUB).is_some());
    assert_eq!(s.turn.step, Step::End);
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(s.object(bear).unwrap().tapped);
    assert_eq!(s.player(P0).life, 20);
}

/// Mystifying Maze can't exile a creature that isn't attacking.
#[test]
fn mystifying_maze_needs_an_attacking_target() {
    let s = Scenario::new()
        .battlefield(P0, &[MYSTIFYING_MAZE])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let maze = s.find_on_battlefield(P0, &MYSTIFYING_MAZE).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let index = ability_index(&s, maze, "Exile target attacking");
    assert!(
        activate(
            &s,
            P0,
            maze,
            index,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Quicksand: "{T}: Add {C}. {T}, Sacrifice this land: Target attacking
/// creature without flying gets -1/-2 until end of turn." — a 2/2 attacker
/// dies; a flying attacker can't be targeted.
#[test]
fn quicksand_shrinks_an_attacker_without_flying() {
    let (s, ids) = opponent_attacks(&[BEAR_CUB, SERRA_ANGEL], &[QUICKSAND], 0);
    let quicksand = s.find_on_battlefield(P0, &QUICKSAND).unwrap();
    let index = ability_index(&s, quicksand, "Target attacking creature");
    assert!(
        activate(
            &s,
            P0,
            quicksand,
            index,
            vec![Target::Object(ids[1])],
            Payment::default()
        )
        .is_err()
    );
    let s = activate(
        &s,
        P0,
        quicksand,
        index,
        vec![Target::Object(ids[0])],
        Payment::default(),
    )
    .unwrap();
    assert!(s.find_on_battlefield(P0, &QUICKSAND).is_none());
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
}

/// Oasis: "{T}: Prevent the next 1 damage that would be dealt to target
/// creature this turn." — Shock then deals only 1 to the Bear Cub.
#[test]
fn oasis_prevents_one_damage_to_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[OASIS, MOUNTAIN])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[SHOCK])
        .build();
    let oasis = s.find_on_battlefield(P0, &OASIS).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let index = ability_index(&s, oasis, "Prevent the next 1");
    let s = activate(
        &s,
        P0,
        oasis,
        index,
        vec![Target::Object(bear)],
        Payment::default(),
    )
    .unwrap();
    let s = resolve_top(&s);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(bear)],
        Payment::tap(&[mountain]),
    ));
    assert_eq!(s.object(bear).unwrap().damage, 1);
}
