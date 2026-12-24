//! Midnight Hunt Commander (MIC): blue cards.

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

// ----- Cleaver Skaab -------------------------------------------------------------------------

#[test]
fn cleaver_skaab_doubles_the_sacrificed_zombie() {
    let s = Scenario::new()
        .battlefield(P0, &[CLEAVER_SKAAB, WALKING_CORPSE])
        .counters(P0, &WALKING_CORPSE, CounterKind::PlusOnePlusOne, 2)
        .build();
    let skaab = bf(&s, P0, &CLEAVER_SKAAB);
    let i = ability_index(&s, skaab, "two tokens");
    assert!(
        activate(&full(&s, P0), P0, skaab, i, vec![], sacrificing(skaab)).is_err(),
        "another Zombie"
    );
    let corpse = bf(&s, P0, &WALKING_CORPSE);
    let s =
        resolve_top(&activate(&full(&s, P0), P0, skaab, i, vec![], sacrificing(corpse)).unwrap());
    let corpses = named_all(&s, P0, "Walking Corpse");
    assert_eq!(corpses.len(), 2);
    assert_eq!(pt(&s, corpses[0]), (2, 2), "the counters aren't copied");
    // Ruling: a token can be sacrificed and copied too.
    let mut s = s;
    s.object_mut(skaab).unwrap().tapped = false;
    let s = resolve_top(
        &activate(&full(&s, P0), P0, skaab, i, vec![], sacrificing(corpses[0])).unwrap(),
    );
    assert_eq!(named_all(&s, P0, "Walking Corpse").len(), 3);
}

#[test]
fn cleaver_skaab_copies_what_a_clone_was_copying() {
    let s = Scenario::new()
        .battlefield(P0, &[CLEAVER_SKAAB])
        .battlefield(P1, &[SCATHE_ZOMBIES])
        .hand(P0, &[CLONE])
        .build();
    let theirs = bf(&s, P1, &SCATHE_ZOMBIES);
    let s = choose(&spell(&s, P0, &CLONE, vec![]), P0, vec![theirs]);
    let clone = named_all(&s, P0, "Scathe Zombies")[0];
    let skaab = bf(&s, P0, &CLEAVER_SKAAB);
    let i = ability_index(&s, skaab, "two tokens");
    let s =
        resolve_top(&activate(&full(&s, P0), P0, skaab, i, vec![], sacrificing(clone)).unwrap());
    assert_eq!(named_all(&s, P0, "Scathe Zombies").len(), 2);
}

// ----- Curse of Unbinding ----------------------------------------------------------------------

/// P0 enchants P1 with the Curse, and P1's upkeep trigger resolves.
fn unbinding(library: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .hand(P0, &[CURSE_OF_UNBINDING])
        .unknown_library(P0, 5)
        .library(P1, library)
        .build();
    let s = spell(&s, P0, &CURSE_OF_UNBINDING, vec![Target::Player(P1)]);
    resolve_top(&advance_until(&s, |s| {
        s.turn.active_player == P1 && !s.stack.is_empty()
    }))
}

#[test]
fn curse_of_unbinding_steals_the_next_creature_card() {
    let s = unbinding(&[FOREST, LIGHTNING_BOLT, GRIZZLY_BEARS, HILL_GIANT]);
    assert_eq!(s.object(bf(&s, P0, &GRIZZLY_BEARS)).unwrap().owner, P1);
    assert_eq!(s.player(P1).graveyard.len(), 2);
    assert_eq!(s.player(P1).library.len(), 1);
}

#[test]
fn curse_of_unbinding_without_a_creature_card_empties_the_library() {
    let s = unbinding(&[FOREST, FOREST, LIGHTNING_BOLT]);
    assert_eq!(s.player(P1).graveyard.len(), 3);
    assert!(s.player(P1).library.is_empty());
}

// ----- Empty the Laboratory --------------------------------------------------------------------

fn laboratory(battlefield: &[OracleId], library: &[OracleId], x: u32) -> GameState {
    let s = Scenario::new()
        .hand(P0, &[EMPTY_THE_LABORATORY])
        .battlefield(P0, battlefield)
        .library(P0, library)
        .build();
    resolve_top(&cast_x(
        &full(&s, P0),
        P0,
        &EMPTY_THE_LABORATORY,
        vec![],
        x,
        Payment::from_pool(),
    ))
}

#[test]
fn empty_the_laboratory_replaces_the_sacrificed_zombies() {
    let s = laboratory(
        &[WALKING_CORPSE, WALKING_CORPSE, WALKING_CORPSE],
        &[
            FOREST,
            SCATHE_ZOMBIES,
            GRIZZLY_BEARS,
            SCATHE_ZOMBIES,
            HILL_GIANT,
        ],
        2,
    );
    let two = named_all(&s, P0, "Walking Corpse")[..2].to_vec();
    let s = choose(&s, P0, two);
    assert_eq!(named_all(&s, P0, "Walking Corpse").len(), 1);
    assert_eq!(named_all(&s, P0, "Scathe Zombies").len(), 2);
    let library = &s.player(P0).library;
    assert_eq!(library.len(), 3);
    assert_eq!(
        *library.first().unwrap(),
        find_in_library(&s, P0, &HILL_GIANT).unwrap()
    );
}

#[test]
fn empty_the_laboratory_counts_the_zombies_really_sacrificed() {
    let s = laboratory(&[WALKING_CORPSE], &[SCATHE_ZOMBIES, SCATHE_ZOMBIES], 3);
    assert_eq!(named_all(&s, P0, "Scathe Zombies").len(), 1);
    assert_eq!(s.player(P0).library.len(), 1);
    let s = laboratory(&[WALKING_CORPSE], &[SCATHE_ZOMBIES], 0);
    assert_eq!(s.player(P0).library.len(), 1);
    bf(&s, P0, &WALKING_CORPSE);
}

#[test]
fn empty_the_laboratory_puts_them_in_together() {
    // Ruling: each Noxious Ghoul sees the other enter: four triggers.
    let s = laboratory(
        &[WALKING_CORPSE, WALKING_CORPSE],
        &[NOXIOUS_GHOUL, NOXIOUS_GHOUL],
        2,
    );
    assert_eq!(s.stack.len(), 4);
}

// ----- Hordewing Skaab -------------------------------------------------------------------------

#[test]
fn hordewing_skaab_flies_with_the_zombies_and_loots() {
    let build = |answer: usize| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[HORDEWING_SKAAB, WALKING_CORPSE, GRIZZLY_BEARS])
            .battlefield(P1, &[SCATHE_ZOMBIES])
            .hand(P0, &[FOREST])
            .library(P0, &[LIGHTNING_BOLT, FOREST])
            .build();
        let corpse = bf(&s, P0, &WALKING_CORPSE);
        let skaab = bf(&s, P0, &HORDEWING_SKAAB);
        assert!(s.has_keyword(skaab, Keyword::Flying) && s.has_keyword(corpse, Keyword::Flying));
        assert!(!s.has_keyword(bf(&s, P0, &GRIZZLY_BEARS), Keyword::Flying));
        assert!(!s.has_keyword(bf(&s, P1, &SCATHE_ZOMBIES), Keyword::Flying));
        let s = attack(&s, P0, &[corpse, skaab], P1);
        let s = advance_until(&s, |s| {
            s.turn.step == Step::CombatDamage && s.priority.is_some()
        });
        assert_eq!(s.stack.len(), 1, "one trigger for both Zombies");
        option(&resolve_top(&s), P0, answer)
    };
    let s = build(1);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
    let s = build(0);
    assert!(s.pending.is_none());
    assert_eq!(
        (s.player(P0).hand.len(), s.player(P0).graveyard.len()),
        (1, 0)
    );
}

#[test]
fn hordewing_skaab_ignores_other_creatures() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HORDEWING_SKAAB, GRIZZLY_BEARS])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    assert_eq!(s.player(P1).life, 18);
    assert!(s.stack.is_empty());
}

// ----- Shadow Kin --------------------------------------------------------------------------------

/// Shadow Kin's upkeep trigger has milled Giant, Forest, Forest / Bears.
fn shadow_kin() -> GameState {
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[SHADOW_KIN])
        .library(
            P0,
            &[
                FOREST,
                GRIZZLY_BEARS,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
            ],
        )
        .library(
            P1,
            &[
                HILL_GIANT,
                FOREST,
                FOREST,
                FOREST,
                LLANOWAR_ELVES,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
            ],
        )
        .graveyard(P1, &[SCATHE_ZOMBIES])
        .build();
    let s = advance_until(&s, |s| s.turn.active_player == P0 && !s.stack.is_empty());
    resolve_top(&s)
}

#[test]
fn shadow_kin_becomes_a_milled_creature_and_keeps_the_ability() {
    let s = shadow_kin();
    assert_eq!(
        (s.player(P0).graveyard.len(), s.player(P1).graveyard.len()),
        (3, 4)
    );
    let kin = bf(&s, P0, &SHADOW_KIN);
    let zombies = s.find_in_graveyard(P1, &SCATHE_ZOMBIES).unwrap();
    assert!(rejects(&s, P0, vec![zombies]), "not milled this way");
    let giant = s.find_in_graveyard(P1, &HILL_GIANT).unwrap();
    let s = choose(&s, P0, vec![giant]);
    assert_eq!(exiled_owned_by(&s, P1).len(), 1);
    assert_eq!(s.characteristics(kin).unwrap().name, "Hill Giant");
    assert_eq!(pt(&s, kin), (3, 3));
    assert!(!s.has_keyword(kin, Keyword::Flash));
    // "Except it has this ability": it can change again.
    let s = advance_until(&s, |s| s.turn.number == 5 && !s.stack.is_empty());
    let s = resolve_top(&s);
    let elves = s.find_in_graveyard(P1, &LLANOWAR_ELVES);
    let elves = elves.expect("the ability came along and milled");
    let s = choose(&s, P0, vec![elves]);
    assert_eq!(s.characteristics(kin).unwrap().name, "Llanowar Elves");
}

#[test]
fn shadow_kin_may_stay_itself() {
    let s = choose(&shadow_kin(), P0, vec![]);
    let kin = bf(&s, P0, &SHADOW_KIN);
    assert_eq!(s.characteristics(kin).unwrap().name, "Shadow Kin");
    assert!(s.exile.is_empty());
}

// ----- Visions of Duplicity ------------------------------------------------------------------------

#[test]
fn visions_of_duplicity_swaps_nothing_between_one_players_creatures() {
    let s = Scenario::new()
        .hand(P0, &[VISIONS_OF_DUPLICITY])
        .battlefield(P0, &[WALKING_CORPSE])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let bears = Target::Object(bf(&s, P1, &GRIZZLY_BEARS));
    let giant = Target::Object(bf(&s, P1, &HILL_GIANT));
    let mine = Target::Object(bf(&s, P0, &WALKING_CORPSE));
    let from_pool = Payment::from_pool;
    let s = full(&s, P0);
    assert!(
        try_cast(
            &s,
            P0,
            &VISIONS_OF_DUPLICITY,
            vec![mine, bears],
            from_pool()
        )
        .is_err()
    );
    assert!(
        try_cast(
            &s,
            P0,
            &VISIONS_OF_DUPLICITY,
            vec![bears, bears],
            from_pool()
        )
        .is_err()
    );
    // Rule 701.12b: both have the same controller, so nothing happens.
    let s = spell(&s, P0, &VISIONS_OF_DUPLICITY, vec![bears, giant]);
    assert_eq!(s.permanents_controlled_by(P1).len(), 2);
    assert!(
        flashback(
            &s,
            &VISIONS_OF_DUPLICITY,
            ManaType::Blue,
            9,
            vec![bears, giant]
        )
        .is_err()
    );
    let s = flashback(
        &s,
        &VISIONS_OF_DUPLICITY,
        ManaType::Blue,
        10,
        vec![bears, giant],
    )
    .unwrap();
    assert_eq!(exiled_owned_by(&resolve_top(&s), P0).len(), 1);
}
