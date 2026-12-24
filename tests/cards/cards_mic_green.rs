//! Midnight Hunt Commander (MIC): green cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// The state with plenty of mana in this player's pool.
fn full(s: &GameState, p: PlayerId) -> GameState {
    let mut s = s.clone();
    for m in [
        ManaType::White,
        ManaType::Blue,
        ManaType::Black,
        ManaType::Red,
        ManaType::Green,
        ManaType::Colorless,
    ] {
        s.player_mut(p).mana_pool.add(m, 12);
    }
    s
}

/// Casts a card from hand with plenty of mana and lets it resolve.
fn spell(s: &GameState, p: PlayerId, card: &OracleId, targets: Vec<Target>) -> GameState {
    resolve_top(&cast(&full(s, p), p, card, targets, Payment::from_pool()))
}

/// The permanents with this name a player controls (rule 111.4: a token's
/// name ends in "Token").
fn named_all(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents_controlled_by(p)
        .into_iter()
        .filter(|id| {
            s.characteristics(*id)
                .unwrap()
                .name
                .trim_end_matches(" Token")
                == name
        })
        .collect()
}

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn rejects(s: &GameState, p: PlayerId, objects: Vec<ObjectId>) -> bool {
    apply(
        s,
        GameAction::ChooseObjects { player: p, objects },
        &ApplyFlags::NONE,
    )
    .is_err()
}

/// Casts it from the graveyard for its flashback cost with exactly `n` mana
/// of this color.
fn flashback(
    s: &GameState,
    card: &OracleId,
    mana: ManaType,
    n: u32,
    targets: Vec<Target>,
) -> Result<GameState, InvalidAction> {
    let mut s = s.clone();
    s.player_mut(P0).mana_pool = Default::default();
    s.player_mut(P0).mana_pool.add(mana, n);
    let card = s.find_in_graveyard(P0, card).unwrap();
    let payment = Payment {
        alternative: Some(AlternativeCost::Flashback),
        ..Payment::from_pool()
    };
    cast_from(&s, P0, card, targets, payment)
}

// ----- Celebrate the Harvest -----------------------------------------------------------------------

#[test]
fn celebrate_the_harvest_finds_a_basic_for_each_different_power() {
    let s = Scenario::new()
        .hand(P0, &[CELEBRATE_THE_HARVEST])
        .battlefield(P0, &[LLANOWAR_ELVES, GRIZZLY_BEARS, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .library(P0, &[FOREST, FOREST, FOREST, HILL_GIANT])
        .build();
    let s = spell(&s, P0, &CELEBRATE_THE_HARVEST, vec![]);
    let forests = s.player(P0).library[..3].to_vec();
    assert!(rejects(&s, P0, forests.clone()), "two powers: 1 and 2");
    let s = choose(&s, P0, forests[..2].to_vec());
    let found = named_all(&s, P0, "Forest");
    assert_eq!(found.len(), 2);
    assert!(found.iter().all(|id| s.object(*id).unwrap().tapped));
}

// ----- Curse of Clinging Webs ------------------------------------------------------------------------

#[test]
fn curse_of_clinging_webs_exiles_the_dead_and_spins_a_spider() {
    let s = Scenario::new()
        .hand(
            P0,
            &[CURSE_OF_CLINGING_WEBS, MURDER, MURDER, MURDER, CREMATE],
        )
        .battlefield(P0, &[LLANOWAR_ELVES])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .unknown_library(P0, 5)
        .build();
    let s = spell(&s, P0, &CURSE_OF_CLINGING_WEBS, vec![Target::Player(P1)]);
    let elves = bf(&s, P0, &LLANOWAR_ELVES);
    let s = spell(&s, P0, &MURDER, vec![Target::Object(elves)]);
    assert!(s.stack.is_empty(), "not the enchanted player's");
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_stack(&spell(&s, P0, &MURDER, vec![Target::Object(bears)]));
    assert_eq!(exiled_owned_by(&s, P1).len(), 1);
    let spiders = named_all(&s, P0, "Spider");
    assert_eq!(spiders.len(), 1);
    assert_eq!(pt(&s, spiders[0]), (1, 2));
    assert!(s.has_keyword(spiders[0], Keyword::Reach));
    // Ruling: with the card gone in response, the Spider still comes.
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = spell(&s, P0, &MURDER, vec![Target::Object(giant)]);
    assert_eq!(s.stack.len(), 1);
    let dead = s.find_in_graveyard(P1, &HILL_GIANT).unwrap();
    let s = resolve_stack(&spell(&s, P0, &CREMATE, vec![Target::Object(dead)]));
    assert_eq!(named_all(&s, P0, "Spider").len(), 2);
}

#[test]
fn curse_of_clinging_webs_ignores_tokens() {
    let s = Scenario::new()
        .hand(P0, &[CURSE_OF_CLINGING_WEBS, RAISE_THE_ALARM, MURDER])
        .build();
    let s = spell(&s, P0, &CURSE_OF_CLINGING_WEBS, vec![Target::Player(P0)]);
    let s = spell(&s, P0, &RAISE_THE_ALARM, vec![]);
    let soldier = named_all(&s, P0, "Soldier")[0];
    let s = spell(&s, P0, &MURDER, vec![Target::Object(soldier)]);
    assert!(s.stack.is_empty());
}

// ----- Heronblade Elite --------------------------------------------------------------------------------

#[test]
fn heronblade_elite_grows_with_humans_and_taps_for_its_power() {
    let s = Scenario::new()
        .battlefield(P0, &[HERONBLADE_ELITE])
        .hand(P0, &[ELITE_VANGUARD, GRIZZLY_BEARS])
        .build();
    let elite = bf(&s, P0, &HERONBLADE_ELITE);
    assert!(s.has_keyword(elite, Keyword::Vigilance));
    let s = spell(&s, P0, &GRIZZLY_BEARS, vec![]);
    assert!(s.stack.is_empty());
    let s = resolve_stack(&spell(&s, P0, &ELITE_VANGUARD, vec![]));
    assert_eq!(plus(&s, elite), 1);
    let i = s
        .abilities_of(elite)
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .unwrap();
    let mut s = s;
    s.player_mut(P0).mana_pool = Default::default();
    let s = activate_for_mana(&s, P0, elite, i, Payment::default(), ManaType::Blue).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 2);
    assert!(s.stack.is_empty(), "a mana ability");
}

// ----- Kurbis, Harvest Celebrant -------------------------------------------------------------------------

#[test]
fn kurbis_counts_all_the_mana_and_shields_a_creature() {
    let s = Scenario::new()
        .hand(
            P0,
            &[KURBIS_HARVEST_CELEBRANT, LIGHTNING_BOLT, LIGHTNING_BOLT],
        )
        .battlefield(P0, &[GRIZZLY_BEARS, LLANOWAR_ELVES])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .build();
    let s = resolve_top(&cast_x(
        &full(&s, P0),
        P0,
        &KURBIS_HARVEST_CELEBRANT,
        vec![],
        2,
        Payment::from_pool(),
    ));
    let kurbis = bf(&s, P0, &KURBIS_HARVEST_CELEBRANT);
    assert_eq!(plus(&s, kurbis), 4, "four mana spent");
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let elves = bf(&s, P0, &LLANOWAR_ELVES);
    let shield = |s: &GameState, id| {
        use_ability(
            s,
            P0,
            &KURBIS_HARVEST_CELEBRANT,
            "Prevent all",
            vec![Target::Object(id)],
        )
    };
    assert!(shield(&s, elves).is_err(), "no +1/+1 counter on it");
    assert!(shield(&s, kurbis).is_err(), "another creature");
    let mut s = resolve_top(&shield(&s, bears).unwrap());
    assert_eq!(plus(&s, kurbis), 3);
    // Ruling: it stays shielded without its counters.
    s.object_mut(bears).unwrap().counters.clear();
    let s = spell(&s, P0, &LIGHTNING_BOLT, vec![Target::Object(bears)]);
    let s = spell(&s, P0, &LIGHTNING_BOLT, vec![Target::Object(bears)]);
    assert_eq!(bf(&s, P0, &GRIZZLY_BEARS), bears);
}

#[test]
fn clone_of_kurbis_counts_the_mana_spent_on_clone() {
    let s = Scenario::new()
        .hand(P0, &[CLONE])
        .battlefield(P1, &[KURBIS_HARVEST_CELEBRANT])
        .counters(
            P1,
            &KURBIS_HARVEST_CELEBRANT,
            CounterKind::PlusOnePlusOne,
            2,
        )
        .build();
    let theirs = bf(&s, P1, &KURBIS_HARVEST_CELEBRANT);
    let s = choose(&spell(&s, P0, &CLONE, vec![]), P0, vec![theirs]);
    let clone = named_all(&s, P0, "Kurbis, Harvest Celebrant")[0];
    assert_eq!(plus(&s, clone), 4);
}

// ----- Ruinous Intrusion -----------------------------------------------------------------------------------

#[test]
fn ruinous_intrusion_grows_a_creature_by_the_exiled_permanents_mana_value() {
    let s = Scenario::new()
        .hand(P0, &[RUINOUS_INTRUSION])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[ASHNODS_ALTAR])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let altar = bf(&s, P1, &ASHNODS_ALTAR);
    let s = spell(
        &s,
        P0,
        &RUINOUS_INTRUSION,
        vec![Target::Object(altar), Target::Object(bears)],
    );
    assert_eq!(exiled_owned_by(&s, P1).len(), 1);
    assert_eq!(plus(&s, bears), 3);
}

#[test]
fn ruinous_intrusion_looks_at_the_permanent_not_the_card() {
    // Ruling: as it last existed on the battlefield. The copy's mana value
    // is Ashnod's Altar's 3; the card's is 2.
    let s = Scenario::new()
        .hand(P0, &[RUINOUS_INTRUSION, COPY_ARTIFACT])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[ASHNODS_ALTAR])
        .build();
    let theirs = bf(&s, P1, &ASHNODS_ALTAR);
    let s = choose(&spell(&s, P0, &COPY_ARTIFACT, vec![]), P0, vec![theirs]);
    let copy = named_all(&s, P0, "Ashnod's Altar")[0];
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = spell(
        &s,
        P0,
        &RUINOUS_INTRUSION,
        vec![Target::Object(copy), Target::Object(bears)],
    );
    assert_eq!(plus(&s, bears), 3);
}

#[test]
fn ruinous_intrusion_with_its_first_target_gone_adds_nothing() {
    let s = Scenario::new()
        .hand(P0, &[RUINOUS_INTRUSION])
        .battlefield(
            P0,
            &[GRIZZLY_BEARS, TORMODS_CRYPT, ASHNODS_ALTAR, LLANOWAR_ELVES],
        )
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let crypt = bf(&s, P0, &TORMODS_CRYPT);
    let s = cast(
        &full(&s, P0),
        P0,
        &RUINOUS_INTRUSION,
        vec![Target::Object(crypt), Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = activate(
        &s,
        P0,
        crypt,
        0,
        vec![Target::Player(P1)],
        Payment::default(),
    )
    .unwrap();
    let s = resolve_stack(&s);
    assert_eq!(plus(&s, bears), 0);
    assert!(s.find_in_graveyard(P0, &TORMODS_CRYPT).is_some());
}

// ----- Sigardian Zealot --------------------------------------------------------------------------------------

#[test]
fn sigardian_zealot_pumps_creatures_with_different_powers() {
    let s = Scenario::new()
        .battlefield(P0, &[SIGARDIAN_ZEALOT, GRIZZLY_BEARS, LLANOWAR_ELVES])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let zealot = bf(&s, P0, &SIGARDIAN_ZEALOT);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let elves = bf(&s, P0, &LLANOWAR_ELVES);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    assert!(rejects(&s, P0, vec![zealot, giant]), "both have power 3");
    // Any creatures, an opponent's too, and none is a choice.
    choose(&s, P0, vec![giant, bears]);
    choose(&s, P0, vec![]);
    let s = choose(&s, P0, vec![zealot, bears, elves]);
    assert_eq!(pt(&s, zealot), (6, 6));
    assert_eq!(pt(&s, bears), (5, 5), "X is its power as it resolves, 3");
    assert_eq!(pt(&s, elves), (4, 4));
    assert_eq!(pt(&s, giant), (3, 3));
    assert!(
        [zealot, bears, elves]
            .iter()
            .all(|c| s.has_keyword(*c, Keyword::Vigilance))
    );
    assert!(!s.has_keyword(giant, Keyword::Vigilance));
}

// ----- Visions of Dominance -----------------------------------------------------------------------------------

#[test]
fn visions_of_dominance_adds_one_then_doubles() {
    let s = Scenario::new()
        .hand(P0, &[VISIONS_OF_DOMINANCE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .counters(P1, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = spell(&s, P0, &VISIONS_OF_DOMINANCE, vec![Target::Object(bears)]);
    assert_eq!(plus(&s, bears), 4);
    let on_bears = || vec![Target::Object(bears)];
    assert!(flashback(&s, &VISIONS_OF_DOMINANCE, ManaType::Green, 9, on_bears()).is_err());
    let s = resolve_top(
        &flashback(&s, &VISIONS_OF_DOMINANCE, ManaType::Green, 10, on_bears()).unwrap(),
    );
    assert_eq!(plus(&s, bears), 10);
    assert_eq!(exiled_owned_by(&s, P0).len(), 1);
}

#[test]
fn ruinous_intrusion_may_take_one_permanent_for_both_targets() {
    // Rule 115.3: each "target" is its own word, so an artifact creature you
    // control may be both; exiled, it gets nothing.
    let s = Scenario::new()
        .hand(P0, &[RUINOUS_INTRUSION])
        .battlefield(P0, &[ORNITHOPTER])
        .build();
    let thopter = Target::Object(bf(&s, P0, &ORNITHOPTER));
    let s = spell(&s, P0, &RUINOUS_INTRUSION, vec![thopter, thopter]);
    assert_eq!(exiled_owned_by(&s, P0).len(), 1);
    assert!(s.battlefield.is_empty());
}
