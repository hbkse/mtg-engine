//! Foundations Jumpstart, blue cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn tokens_named(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.is_token && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .map_or(0, |o| o.counter(&CounterKind::PlusOnePlusOne))
}

/// Casts the card from the pool; it's left on the stack.
fn cast_pool(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    cast(s, P0, card, targets, Payment::from_pool())
}

/// Player 0 declaring attackers with these creatures, with mana of every
/// kind.
fn attacking(cards: &[OracleId]) -> Scenario {
    plenty(
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, cards)
            .unknown_library(P0, 9)
            .unknown_library(P1, 9),
        P0,
    )
}

fn paid(s: &GameState) -> GameState {
    pay(s, P0, Some(Payment::from_pool()))
}

// ----- Cynette, Jelly Drover -----------------------------------------------------

/// "When Cynette enters or dies, create a 1/1 blue Jellyfish creature token
/// with flying. Creatures you control with flying get +1/+1."
#[test]
fn cynette_jelly_drover_makes_jellyfish_entering_and_dying() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[WIND_DRAKE, GRIZZLY_BEARS])
            .battlefield(P1, &[WIND_DRAKE])
            .hand(P0, &[CYNETTE_JELLY_DROVER, MURDER]),
        P0,
    )
    .build();
    let s = resolve_top(&play(&s, P0, &CYNETTE_JELLY_DROVER, vec![]));
    let jelly = tokens_named(&s, P0, "Jellyfish Token");
    assert_eq!(jelly.len(), 1);
    assert_eq!(pt(&s, jelly[0]), (2, 2));
    assert!(s.has_keyword(jelly[0], Keyword::Flying));
    assert_eq!(pt(&s, bf(&s, P0, &WIND_DRAKE)), (3, 3));
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (2, 2));
    assert_eq!(pt(&s, bf(&s, P1, &WIND_DRAKE)), (2, 2));
    let cynette = bf(&s, P0, &CYNETTE_JELLY_DROVER);
    let s = resolve_top(&cast_pool(&s, &MURDER, vec![Target::Object(cynette)]));
    let s = resolve_top(&s);
    let jelly = tokens_named(&s, P0, "Jellyfish Token");
    assert_eq!(jelly.len(), 2);
    assert_eq!(pt(&s, jelly[1]), (1, 1));
}

// ----- Delightful Discovery ------------------------------------------------------

/// "This spell costs {1} less to cast for each spell your opponents have cast
/// this turn. Scry 2, then draw two cards."
#[test]
fn delightful_discovery_is_cheaper_for_the_opponents_spells() {
    let s = plenty(
        Scenario::new()
            .active_player(P1)
            .hand(P1, &[ANGELS_MERCY, ANGELS_MERCY])
            .hand(P0, &[DELIGHTFUL_DISCOVERY])
            .library(P0, &[ISLAND, SWAMP, FOREST, PLAINS])
            .mana(P0, ManaType::Blue, 3),
        P1,
    )
    .build();
    let cheaper = |s: &GameState| {
        let s = act(s, GameAction::pass(P1));
        try_cast(&s, P0, &DELIGHTFUL_DISCOVERY, vec![], Payment::from_pool())
    };
    let s = cast(&s, P1, &ANGELS_MERCY, vec![], Payment::from_pool());
    assert!(cheaper(&s).is_err(), "one spell: {{3}}{{U}}");
    let s = cast(&s, P1, &ANGELS_MERCY, vec![], Payment::from_pool());
    let s = resolve_top(&cheaper(&s).unwrap());
    // Scry 2, then draw.
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    let s = choose(&s, P0, vec![island]);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert!(s.find_in_hand(P0, &SWAMP).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

// ----- Gilded Scuttler -----------------------------------------------------------

/// "When this creature enters, tap target creature an opponent controls and
/// put a stun counter on it."
#[test]
fn gilded_scuttler_taps_and_stuns() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[GOBLIN_PIKER, HILL_GIANT])
            .hand(P0, &[GILDED_SCUTTLER]),
        P0,
    )
    .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = play(&s, P0, &GILDED_SCUTTLER, vec![]);
    let own = GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(bf(&s, P0, &GRIZZLY_BEARS))],
    };
    assert!(apply(&s, own, &ApplyFlags::NONE).is_err());
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    let hit = s.object(giant).unwrap();
    assert!(hit.tapped);
    assert_eq!(hit.counter(&CounterKind::Named("stun".into())), 1);
}

/// "This creature can't be blocked."
#[test]
fn gilded_scuttler_cant_be_blocked() {
    let s = attacking(&[GILDED_SCUTTLER, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let (crab, bears) = (bf(&s, P0, &GILDED_SCUTTLER), bf(&s, P0, &GRIZZLY_BEARS));
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = to_declare_blockers(&attack(&s, P0, &[crab, bears], P1));
    assert!(try_declare_blocks(&s, P1, &[(giant, crab)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(giant, bears)]).is_ok());
}

// ----- Phantasmal Shieldback -----------------------------------------------------

/// "When this creature becomes the target of a spell or ability, sacrifice
/// it. When this creature dies, draw a card."
#[test]
fn phantasmal_shieldback_pops_and_draws() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[PHANTASMAL_SHIELDBACK])
            .hand(P0, &[GIANT_GROWTH])
            .unknown_library(P0, 2),
        P0,
    )
    .build();
    let turtle = bf(&s, P0, &PHANTASMAL_SHIELDBACK);
    let s = cast_pool(&s, &GIANT_GROWTH, vec![Target::Object(turtle)]);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &PHANTASMAL_SHIELDBACK).is_some());
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
}

// ----- Pol Jamaar, Illusionist ---------------------------------------------------

/// "When Pol Jamaar enters, choose a creature type. Draw a card for each
/// creature you control of that type."
#[test]
fn pol_jamaar_illusionist_draws_for_a_creature_type() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS, GRIZZLY_BEARS, GLORY_SEEKER])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[POL_JAMAAR_ILLUSIONIST])
            .unknown_library(P0, 9),
        P0,
    )
    .build();
    let s = resolve_top(&play(&s, P0, &POL_JAMAAR_ILLUSIONIST, vec![]));
    assert_eq!(name(&s, P0, "Bear").player(P0).hand.len(), 2);
    // Pol Jamaar is a Human itself.
    assert_eq!(name(&s, P0, "Human").player(P0).hand.len(), 2);
    assert_eq!(name(&s, P0, "Goblin").player(P0).hand.len(), 0);
}

// ----- Taeko, the Patient Avalanche ----------------------------------------------

/// "Taeko enters tapped. Whenever another creature you control leaves the
/// battlefield, if it didn't die, scry 1 and put a +1/+1 counter on Taeko."
#[test]
fn taeko_the_patient_avalanche_grows_when_a_creature_leaves_alive() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
            .battlefield(P1, &[GOBLIN_PIKER])
            .hand(
                P0,
                &[TAEKO_THE_PATIENT_AVALANCHE, UNSUMMON, UNSUMMON, MURDER],
            )
            .unknown_library(P0, 3),
        P0,
    )
    .build();
    let s = play(&s, P0, &TAEKO_THE_PATIENT_AVALANCHE, vec![]);
    let taeko = bf(&s, P0, &TAEKO_THE_PATIENT_AVALANCHE);
    assert!(s.object(taeko).unwrap().tapped);
    let on = |s: &GameState, card: &OracleId, p, what: &OracleId| {
        resolve_top(&cast_pool(s, card, vec![Target::Object(bf(s, p, what))]))
    };
    // One that dies, and an opponent's, don't count.
    let s = on(&s, &MURDER, P0, &HILL_GIANT);
    assert!(s.stack.is_empty());
    let s = on(&s, &UNSUMMON, P1, &GOBLIN_PIKER);
    assert!(s.stack.is_empty());
    let s = on(&s, &UNSUMMON, P0, &GRIZZLY_BEARS);
    let s = keep_all(&resolve_top(&s));
    assert_eq!(plus_counters(&s, taeko), 1);
}

/// "Whenever Taeko attacks, you may pay {U/B}. When you do, target attacking
/// creature can't be blocked this turn."
#[test]
fn taeko_the_patient_avalanche_slips_an_attacker_past() {
    let s = attacking(&[TAEKO_THE_PATIENT_AVALANCHE, GRIZZLY_BEARS, WIND_DRAKE])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let taeko = bf(&s, P0, &TAEKO_THE_PATIENT_AVALANCHE);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&attack(&s, P0, &[taeko, bears], P1));
    assert!(pay(&s, P0, None).stack.is_empty());
    let s = paid(&s);
    let idle = GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(bf(&s, P0, &WIND_DRAKE))],
    };
    assert!(apply(&s, idle, &ApplyFlags::NONE).is_err());
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(giant, bears)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(giant, taeko)]).is_ok());
}

// ----- Neerdiv, Devious Diver ----------------------------------------------------

/// "Whenever Neerdiv becomes tapped, target player mills cards equal to its
/// power."
#[test]
fn neerdiv_devious_diver_mills_its_power_when_tapped() {
    let s = attacking(&[NEERDIV_DEVIOUS_DIVER])
        .counters(P0, &NEERDIV_DEVIOUS_DIVER, CounterKind::PlusOnePlusOne, 1)
        .build();
    let neerdiv = bf(&s, P0, &NEERDIV_DEVIOUS_DIVER);
    let s = attack(&s, P0, &[neerdiv], P1);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).graveyard.len(), 3);
    assert!(s.player(P0).graveyard.is_empty());
}

fn diving(graveyard: &[OracleId]) -> GameState {
    plenty(
        Scenario::new()
            .battlefield(P0, &[NEERDIV_DEVIOUS_DIVER])
            .hand(P0, &[THINK_TWICE])
            .graveyard(P0, graveyard)
            .unknown_library(P0, 9),
        P0,
    )
    .build()
}

/// "Whenever you cast a spell from your graveyard ..., draw a card and put a
/// +1/+1 counter on Neerdiv.": a flashback spell, not one from hand.
#[test]
fn neerdiv_devious_diver_sees_a_spell_cast_from_the_graveyard() {
    let s = diving(&[THINK_TWICE]);
    let neerdiv = bf(&s, P0, &NEERDIV_DEVIOUS_DIVER);
    assert_eq!(cast_pool(&s, &THINK_TWICE, vec![]).stack.len(), 1);
    let card = s.find_in_graveyard(P0, &THINK_TWICE).unwrap();
    let flashback = Payment {
        alternative: Some(AlternativeCost::Flashback),
        ..Payment::from_pool()
    };
    let s = cast_from(&s, P0, card, vec![], flashback).unwrap();
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert_eq!(plus_counters(&s, neerdiv), 1);
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// "... or activate an ability of a card in your graveyard": unearth, an
/// ability whose cost exiles the card, and a mana ability (the words except
/// none).
#[test]
fn neerdiv_devious_diver_sees_abilities_of_cards_in_the_graveyard() {
    let s = diving(&[DREGSCAPE_ZOMBIE, ICHOR_DRINKER, JACK_O_LANTERN]);
    let neerdiv = bf(&s, P0, &NEERDIV_DEVIOUS_DIVER);
    let use_from_graveyard = |s: &GameState, card: &OracleId| {
        let id = s.find_in_graveyard(P0, card).unwrap();
        let abilities = s.object(id).unwrap().card.abilities.len();
        (0..abilities)
            .find_map(|i| {
                activate_for_mana(s, P0, id, i, Payment::from_pool(), ManaType::Blue)
                    .or_else(|_| activate(s, P0, id, i, vec![], Payment::from_pool()))
                    .ok()
            })
            .expect("an ability to activate from the graveyard")
    };
    let after = use_from_graveyard(&s, &DREGSCAPE_ZOMBIE);
    let after = resolve_top(&after);
    assert_eq!(plus_counters(&after, neerdiv), 1);
    assert_eq!(after.player(P0).hand.len(), 2);
    // Exiled as the cost is paid; it was in the graveyard as the ability was
    // activated.
    let after = use_from_graveyard(&s, &ICHOR_DRINKER);
    let after = resolve_top(&after);
    assert_eq!(plus_counters(&after, neerdiv), 1);
    let after = use_from_graveyard(&s, &JACK_O_LANTERN);
    let after = resolve_top(&after);
    assert_eq!(plus_counters(&after, neerdiv), 1);
}

/// An ability of a permanent isn't one of a card in the graveyard.
#[test]
fn neerdiv_devious_diver_ignores_abilities_on_the_battlefield() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[NEERDIV_DEVIOUS_DIVER, JACK_O_LANTERN, FOREST])
            .unknown_library(P0, 9),
        P0,
    )
    .build();
    let s = act(&s, GameAction::activate(P0, bf(&s, P0, &FOREST), 0).build());
    assert!(s.stack.is_empty());
    // It's sacrificed for its own cost, and then in the graveyard.
    let s = use_ability(
        &s,
        P0,
        &JACK_O_LANTERN,
        "Sacrifice this artifact",
        vec![Target::Unchosen],
    )
    .or_else(|_| use_ability(&s, P0, &JACK_O_LANTERN, "Sacrifice this artifact", vec![]))
    .unwrap();
    assert_eq!(s.stack.len(), 1);
}
