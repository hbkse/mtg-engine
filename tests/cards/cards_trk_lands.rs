//! Behaviour tests for the Star Trek (TRK) lands: each test plays or
//! activates the land and checks the result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn resolve_all(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() {
        assert!(s.pending.is_none(), "unexpected decision {:?}", s.pending);
        s = resolve_top(&s);
    }
    s
}

fn new_planets(s: &GameState) -> Vec<(ObjectId, bool)> {
    s.permanents()
        .filter(|o| o.controller == P0 && o.card.is_token && o.card.name == "New Planet")
        .map(|o| (o.id, o.tapped))
        .collect()
}

/// The index of a land's `{T}: Add ...` mana ability.
fn mana_index(s: &GameState, land: ObjectId) -> usize {
    s.abilities_of(land)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap()
}

/// The Planet lands: "This land enters tapped. When this land enters, you
/// gain 1 life. {T}: Add {A} or {B}."
#[test]
fn the_planet_lands_enter_tapped_gain_life_and_make_two_colors() {
    let planets: [(OracleId, [ManaType; 2]); 10] = [
        (ANDORIA, [ManaType::Blue, ManaType::Red]),
        (BAJOR, [ManaType::Red, ManaType::White]),
        (CARDASSIA_PRIME, [ManaType::White, ManaType::Black]),
        (EARTH_SECTOR_001, [ManaType::Green, ManaType::Blue]),
        (FERENGINAR, [ManaType::Black, ManaType::Green]),
        (ORION, [ManaType::Red, ManaType::Green]),
        (QONOS, [ManaType::Black, ManaType::Red]),
        (RISA, [ManaType::Green, ManaType::White]),
        (ROMULUS, [ManaType::Blue, ManaType::Black]),
        (VULCAN, [ManaType::White, ManaType::Blue]),
    ];
    for (card, colors) in planets {
        let s = Scenario::new()
            .hand(P0, std::slice::from_ref(&card))
            .build();
        let s = resolve_all(&play_land(&s, P0, &card));
        let land = s.find_on_battlefield(P0, &card).unwrap();
        assert!(s.object(land).unwrap().tapped, "{card}: enters tapped");
        assert_eq!(s.player(P0).life, 21, "{card}: gain 1 life");
        assert!(s.characteristics(land).unwrap().has_subtype("Planet"));
        // Untapped, it makes either colour.
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&card))
            .build();
        let land = s.find_on_battlefield(P0, &card).unwrap();
        let i = mana_index(&s, land);
        for color in colors {
            let tapped = activate_for_mana(&s, P0, land, i, Payment::default(), color).unwrap();
            assert_eq!(tapped.player(P0).mana_pool.total(), 1);
            assert!(tapped.object(land).unwrap().tapped);
        }
    }
}

/// The five "outpost" lands enter tapped unless you control two or more
/// other lands, and trigger only when they enter untapped.
fn outpost_position(card: &OracleId, other_lands: usize) -> GameState {
    let lands = vec![FOREST; other_lands];
    Scenario::new()
        .battlefield(P0, &lands)
        .hand(P0, std::slice::from_ref(card))
        .library(P0, &[PLAINS, FOREST, ISLAND])
        .battlefield(P1, &[SERRA_ANGEL])
        .build()
}

fn assert_enters_tapped_without_trigger(card: &OracleId) {
    for lands in [0, 1] {
        let s = play_land(&outpost_position(card, lands), P0, card);
        let land = s.find_on_battlefield(P0, card).unwrap();
        assert!(s.object(land).unwrap().tapped, "{lands} other lands");
        assert!(s.stack.is_empty() && s.pending.is_none(), "no trigger");
    }
    let s = play_land(&outpost_position(card, 2), P0, card);
    let land = s.find_on_battlefield(P0, card).unwrap();
    assert!(!s.object(land).unwrap().tapped, "two other lands");
    assert!(
        matches!(s.pending, Some(Decision::TriggerMode { .. })),
        "the trigger asks for its mode: {:?}",
        s.pending
    );
}

fn surveil_mode(card: &OracleId, mode: usize) -> GameState {
    let s = play_land(&outpost_position(card, 2), P0, card);
    let s = option(&s, P0, mode);
    let s = resolve_top(&s);
    assert!(
        matches!(s.pending, Some(Decision::EffectChoice { .. })),
        "{:?}",
        s.pending
    );
    let top = *s.player(P0).library.first().unwrap();
    choose(&s, P0, vec![top])
}

/// Federation Outpost: "... choose one — You gain 2 life; or surveil 1.
/// {T}: Add {W}."
#[test]
fn federation_outpost_gains_life_or_surveils() {
    assert_enters_tapped_without_trigger(&FEDERATION_OUTPOST);
    let s = play_land(
        &outpost_position(&FEDERATION_OUTPOST, 2),
        P0,
        &FEDERATION_OUTPOST,
    );
    let s = resolve_top(&option(&s, P0, 0));
    assert_eq!(s.player(P0).life, 22);
    let s = surveil_mode(&FEDERATION_OUTPOST, 1);
    assert_eq!(s.player(P0).graveyard.len(), 1);
    let land = Scenario::new()
        .battlefield(P0, &[FEDERATION_OUTPOST])
        .build();
    let l = land.find_on_battlefield(P0, &FEDERATION_OUTPOST).unwrap();
    let i = mana_index(&land, l);
    assert_eq!(
        activate(&land, P0, l, i, vec![], Payment::default())
            .unwrap()
            .player(P0)
            .mana_pool
            .total(),
        1
    );
}

/// Ni'Var Science Academy: "... choose one — Target creature gains flying
/// until end of turn; or surveil 1. {T}: Add {U}."
#[test]
fn nivar_science_academy_grants_flying_or_surveils() {
    assert_enters_tapped_without_trigger(&NIVAR_SCIENCE_ACADEMY);
    let s = play_land(
        &outpost_position(&NIVAR_SCIENCE_ACADEMY, 2),
        P0,
        &NIVAR_SCIENCE_ACADEMY,
    );
    let s = option(&s, P0, 0);
    let bear = s.find_on_battlefield(P0, &FOREST).unwrap();
    let _ = bear;
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(angel)]));
    assert!(s.has_keyword(angel, Keyword::Flying));
    let s = surveil_mode(&NIVAR_SCIENCE_ACADEMY, 1);
    assert_eq!(s.player(P0).graveyard.len(), 1);
}

/// Q Continuum: "... choose one — Target creature gets +1/+1 and gains
/// vigilance until end of turn; or surveil 1. {T}: Add {G}."
#[test]
fn q_continuum_pumps_or_surveils() {
    assert_enters_tapped_without_trigger(&Q_CONTINUUM);
    let s = play_land(&outpost_position(&Q_CONTINUUM, 2), P0, &Q_CONTINUUM);
    let s = option(&s, P0, 0);
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(angel)]));
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(5), Some(5)));
    assert!(s.has_keyword(angel, Keyword::Vigilance));
    let s = surveil_mode(&Q_CONTINUUM, 1);
    assert_eq!(s.player(P0).graveyard.len(), 1);
}

/// Quark's Bar: "... choose one — This land deals 1 damage to each opponent;
/// or surveil 1. {T}: Add {R}."
#[test]
fn quarks_bar_pings_or_surveils() {
    assert_enters_tapped_without_trigger(&QUARKS_BAR);
    let s = play_land(&outpost_position(&QUARKS_BAR, 2), P0, &QUARKS_BAR);
    let s = resolve_top(&option(&s, P0, 0));
    assert_eq!(s.player(P1).life, 19);
    let s = surveil_mode(&QUARKS_BAR, 1);
    assert_eq!(s.player(P0).graveyard.len(), 1);
}

/// The Unicomplex: "... choose one — Put target creature card from your
/// graveyard on top of your library; or surveil 1. {T}: Add {B}."
#[test]
fn the_unicomplex_stacks_a_creature_or_surveils() {
    assert_enters_tapped_without_trigger(&THE_UNICOMPLEX);
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, FOREST])
        .hand(P0, &[THE_UNICOMPLEX])
        .graveyard(P0, &[BEAR_CUB, SET_PHASERS_TO])
        .library(P0, &[PLAINS, FOREST])
        .build();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let phasers = s.find_in_graveyard(P0, &SET_PHASERS_TO).unwrap();
    let s = option(&play_land(&s, P0, &THE_UNICOMPLEX), P0, 0);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(phasers)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a creature card"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bear)]));
    let top = s.object(s.player(P0).library[0]).unwrap();
    assert_eq!(top.card.oracle_id, Some(BEAR_CUB));
    let s = surveil_mode(&THE_UNICOMPLEX, 1);
    assert_eq!(s.player(P0).graveyard.len(), 1);
}

fn anomaly_position(card: &OracleId, mana: &[(ManaType, u32)]) -> (GameState, ObjectId) {
    let mut sc = Scenario::new()
        .battlefield(P0, std::slice::from_ref(card))
        .battlefield(P1, &[SERRA_ANGEL])
        .unknown_library(P0, 6);
    for (m, n) in mana {
        sc = sc.mana(P0, *m, *n);
    }
    let s = sc.build();
    let land = s.find_on_battlefield(P0, card).unwrap();
    (s, land)
}

fn anomaly_ability(s: &GameState, land: ObjectId) -> usize {
    s.abilities_of(land)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if !a.mana_ability))
        .unwrap()
}

fn assert_anomaly_left_a_new_planet(s: &GameState, card: &OracleId) {
    assert!(s.find_on_battlefield(P0, card).is_none(), "sacrificed");
    let planets = new_planets(s);
    assert_eq!(planets.len(), 1);
    assert!(planets[0].1, "tapped");
    assert!(
        s.characteristics(planets[0].0)
            .unwrap()
            .has_subtype("Planet")
    );
}

/// Artificial Anomaly: "{T}: Add {C}. {3}{B}, {T}, Sacrifice this land: Each
/// opponent loses 2 life and you gain 2 life. Create a tapped New Planet."
#[test]
fn artificial_anomaly_drains_two_and_makes_a_planet() {
    let (s, land) = anomaly_position(
        &ARTIFICIAL_ANOMALY,
        &[(ManaType::Black, 1), (ManaType::Colorless, 3)],
    );
    let i = anomaly_ability(&s, land);
    let s = resolve_top(&activate(&s, P0, land, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.player(P0).life, s.player(P1).life), (22, 18));
    assert_anomaly_left_a_new_planet(&s, &ARTIFICIAL_ANOMALY);
    // Without the mana it can't be activated; the first ability is {C}.
    let (s, land) = anomaly_position(&ARTIFICIAL_ANOMALY, &[(ManaType::Black, 1)]);
    assert!(
        activate(
            &s,
            P0,
            land,
            anomaly_ability(&s, land),
            vec![],
            Payment::from_pool()
        )
        .is_err()
    );
    let i = mana_index(&s, land);
    assert_eq!(
        activate(&s, P0, land, i, vec![], Payment::default())
            .unwrap()
            .player(P0)
            .mana_pool
            .total(),
        2
    );
}

/// Gaseous Anomaly: "{5}{U}, {T}, Sacrifice this land: Draw two cards.
/// Create a tapped New Planet."
#[test]
fn gaseous_anomaly_draws_two_and_makes_a_planet() {
    let (s, land) = anomaly_position(
        &GASEOUS_ANOMALY,
        &[(ManaType::Blue, 1), (ManaType::Colorless, 5)],
    );
    let i = anomaly_ability(&s, land);
    let s = resolve_top(&activate(&s, P0, land, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_anomaly_left_a_new_planet(&s, &GASEOUS_ANOMALY);
}

/// Spatial Anomaly: "{4}{R}, {T}, Sacrifice this land: It deals 2 damage to
/// target creature. Create a tapped New Planet."
#[test]
fn spatial_anomaly_deals_two_damage_and_makes_a_planet() {
    let (s, land) = anomaly_position(
        &SPATIAL_ANOMALY,
        &[(ManaType::Red, 1), (ManaType::Colorless, 4)],
    );
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let i = anomaly_ability(&s, land);
    let s =
        resolve_top(&activate(&s, P0, land, i, vec![obj(angel)], Payment::from_pool()).unwrap());
    assert_eq!(s.object(angel).unwrap().damage, 2);
    assert_anomaly_left_a_new_planet(&s, &SPATIAL_ANOMALY);
}

/// Subspace Anomaly: "{4}{W}, {T}, Sacrifice this land: Create two 1/1 red
/// Officer creature tokens. Create a tapped New Planet."
#[test]
fn subspace_anomaly_makes_two_officers_and_a_planet() {
    let (s, land) = anomaly_position(
        &SUBSPACE_ANOMALY,
        &[(ManaType::White, 1), (ManaType::Colorless, 4)],
    );
    let i = anomaly_ability(&s, land);
    let s = resolve_top(&activate(&s, P0, land, i, vec![], Payment::from_pool()).unwrap());
    let officers = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.is_token && o.card.name == "Officer Token")
        .count();
    assert_eq!(officers, 2);
    assert_anomaly_left_a_new_planet(&s, &SUBSPACE_ANOMALY);
}

/// Temporal Anomaly: "{3}{G}, {T}, Sacrifice this land: Mill four cards. You
/// may put a permanent card from among them into your hand. Create a tapped
/// New Planet."
#[test]
fn temporal_anomaly_mills_four_and_takes_a_permanent() {
    let s = Scenario::new()
        .battlefield(P0, &[TEMPORAL_ANOMALY])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 3)
        .library(
            P0,
            &[SET_PHASERS_TO, BEAR_CUB, SAVANNAH_LIONS, PLAINS, FOREST],
        )
        .build();
    let land = s.find_on_battlefield(P0, &TEMPORAL_ANOMALY).unwrap();
    let i = anomaly_ability(&s, land);
    let s = resolve_top(&activate(&s, P0, land, i, vec![], Payment::from_pool()).unwrap());
    assert!(
        matches!(s.pending, Some(Decision::EffectChoice { .. })),
        "{:?}",
        s.pending
    );
    let phasers = s.find_in_graveyard(P0, &SET_PHASERS_TO).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![phasers]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a permanent card"
    );
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![forest]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "not milled"
    );
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = choose(&s, P0, vec![bear]);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert_eq!(
        s.player(P0).graveyard.len(),
        4 - 1 + 1,
        "three milled left, plus the sacrificed land"
    );
    assert_anomaly_left_a_new_planet(&s, &TEMPORAL_ANOMALY);
}

/// Unexplored Territory: "{T}: Add {C}. {1}, {T}, Sacrifice this land: Search
/// your library for a basic land card, put it onto the battlefield tapped,
/// then shuffle."
#[test]
fn unexplored_territory_fetches_a_tapped_basic() {
    let s = Scenario::new()
        .battlefield(P0, &[UNEXPLORED_TERRITORY])
        .mana(P0, ManaType::Colorless, 1)
        .library(P0, &[COMMAND_TOWER, ISLAND])
        .build();
    let land = s.find_on_battlefield(P0, &UNEXPLORED_TERRITORY).unwrap();
    let i = anomaly_ability(&s, land);
    let s = resolve_top(&activate(&s, P0, land, i, vec![], Payment::from_pool()).unwrap());
    let command = find_in_library(&s, P0, &COMMAND_TOWER).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![command]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a basic land"
    );
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    let s = choose(&s, P0, vec![island]);
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    assert!(s.object(island).unwrap().tapped);
    assert!(s.find_on_battlefield(P0, &UNEXPLORED_TERRITORY).is_none());
}

/// Starfleet Academy: "{T}: Add {C}. Federation — {5}, {T}: Choose a color.
/// Add an amount of mana of that color equal to the number of creature types
/// among non-Borg creatures you control."
#[test]
fn starfleet_academy_adds_mana_by_creature_types() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[STARFLEET_ACADEMY, BEAR_CUB, SAVANNAH_LIONS, VEXING_DRONE],
        )
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let academy = s.find_on_battlefield(P0, &STARFLEET_ACADEMY).unwrap();
    let abilities = s.abilities_of(academy);
    let federation = abilities
        .iter()
        .enumerate()
        .filter(|(_, a)| matches!(a, Ability::Activated(a) if a.mana_ability))
        .map(|(i, _)| i)
        .nth(1)
        .unwrap();
    // Bear and Cat (the Borg is ignored): two mana of the chosen colour.
    let s = activate_for_mana(
        &s,
        P0,
        academy,
        federation,
        Payment::from_pool(),
        ManaType::Green,
    )
    .unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 2);
    assert!(s.object(academy).unwrap().tapped);
}

/// Spatial Anomaly (release note): if the target is illegal as the ability
/// resolves, none of it happens, so no New Planet is created (the land was
/// sacrificed as a cost).
#[test]
fn spatial_anomaly_makes_no_planet_if_its_target_is_gone() {
    let s = Scenario::new()
        .battlefield(P0, &[SPATIAL_ANOMALY, ISLAND])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[UNSUMMON])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 4)
        .unknown_library(P0, 6)
        .build();
    let land = s.find_on_battlefield(P0, &SPATIAL_ANOMALY).unwrap();
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let i = anomaly_ability(&s, land);
    let c = activate(&s, P0, land, i, vec![obj(angel)], Payment::from_pool()).unwrap();
    let c = cast(&c, P0, &UNSUMMON, vec![obj(angel)], Payment::tap(&[island]));
    let c = resolve_top(&c);
    assert!(c.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    let c = resolve_top(&c);
    assert!(c.stack.is_empty());
    assert!(new_planets(&c).is_empty(), "the ability did nothing");
    assert!(c.find_on_battlefield(P0, &SPATIAL_ANOMALY).is_none());
}

/// Starfleet Academy: only non-Borg creatures count, so a Borg's own types
/// don't, while a non-Borg that shares one of them counts it.
#[test]
fn starfleet_academy_counts_types_of_non_borg_creatures_only() {
    let academy_mana = |others: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[STARFLEET_ACADEMY])
            .battlefield(P0, others)
            .mana(P0, ManaType::Colorless, 5)
            .build();
        let academy = s.find_on_battlefield(P0, &STARFLEET_ACADEMY).unwrap();
        let federation = s
            .abilities_of(academy)
            .iter()
            .enumerate()
            .filter(|(_, a)| matches!(a, Ability::Activated(a) if a.mana_ability))
            .map(|(i, _)| i)
            .nth(1)
            .unwrap();
        let s = activate_for_mana(
            &s,
            P0,
            academy,
            federation,
            Payment::from_pool(),
            ManaType::Green,
        )
        .unwrap();
        s.player(P0).mana_pool.total()
    };
    // A Borg Rebel alone: nothing counts.
    assert_eq!(academy_mana(&[FREE_BORG_REVOLUTIONARIES]), 0);
    // With a Human Rebel: Human and Rebel count (Rebel through the non-Borg).
    assert_eq!(
        academy_mana(&[FREE_BORG_REVOLUTIONARIES, STEADFAST_GUARD]),
        2
    );
}
