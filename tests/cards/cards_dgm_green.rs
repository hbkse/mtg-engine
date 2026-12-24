//! Behaviour tests for the green Dragon's Maze (DGM) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Casts `card` from hand and resolves everything it causes.
fn enter(s: &GameState, card: &OracleId) -> GameState {
    let mut s = resolve_top(&cast(s, P0, card, vec![], Payment::from_pool()));
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    s
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

#[test]
fn battering_krasis_has_trample_and_evolves() {
    let s = Scenario::new()
        .battlefield(P0, &[BATTERING_KRASIS])
        .hand(P0, &[GRIZZLY_BEARS, LLANOWAR_ELVES])
        .mana(P0, ManaType::Green, 3)
        .build();
    let me = s.find_on_battlefield(P0, &BATTERING_KRASIS).unwrap();
    assert!(s.has_keyword(me, Keyword::Trample));
    // 1/1 is neither bigger in power nor toughness than 2/1.
    let s = enter(&s, &LLANOWAR_ELVES);
    assert_eq!(plus_counters(&s, me), 0);
    let s = enter(&s, &GRIZZLY_BEARS);
    assert_eq!(plus_counters(&s, me), 1);
}

#[test]
fn renegade_krasis_spreads_counters_when_it_evolves() {
    let s = Scenario::new()
        .battlefield(P0, &[RENEGADE_KRASIS, LLANOWAR_ELVES, SERRA_ANGEL])
        .battlefield(P1, &[LLANOWAR_ELVES])
        .counters(P0, &LLANOWAR_ELVES, CounterKind::PlusOnePlusOne, 1)
        .counters(P1, &LLANOWAR_ELVES, CounterKind::PlusOnePlusOne, 1)
        .hand(P0, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 4)
        .build();
    let me = s.find_on_battlefield(P0, &RENEGADE_KRASIS).unwrap();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let theirs = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
    // A 3/3 isn't bigger than 3/2 in power but is in toughness: it evolves.
    let s = enter(&s, &HILL_GIANT);
    assert_eq!(plus_counters(&s, me), 1);
    // Each other creature you control with a +1/+1 counter gets one; it
    // does not get one itself unless it had one before (it now has one).
    assert_eq!(plus_counters(&s, elves), 2);
    assert_eq!(plus_counters(&s, angel), 0);
    assert_eq!(plus_counters(&s, theirs), 1);
}

// ----- Scavenge (rule 702.97) -----

/// `card` in P0's graveyard scavenges onto P0's Grizzly Bears with exactly
/// `mana`; unpaid, the ability is refused. The card is exiled as a cost.
fn scavenge_onto_bears(card: &OracleId, mana: &[(ManaType, u32)]) -> (GameState, ObjectId) {
    let mut sc = Scenario::new()
        .graveyard(P0, std::slice::from_ref(card))
        .battlefield(P0, &[GRIZZLY_BEARS]);
    for (kind, n) in mana {
        sc = sc.mana(P0, *kind, *n);
    }
    let s = sc.build();
    let id = s.find_in_graveyard(P0, card).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, id, "Scavenge");
    let unpaid = Scenario::new()
        .graveyard(P0, std::slice::from_ref(card))
        .battlefield(P0, &[GRIZZLY_BEARS])
        .build();
    let id2 = unpaid.find_in_graveyard(P0, card).unwrap();
    let bears2 = unpaid.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        *card == SLITHERHEAD
            || activate(
                &unpaid,
                P0,
                id2,
                i,
                vec![Target::Object(bears2)],
                Payment::from_pool()
            )
            .is_err(),
        "the cost isn't paid"
    );
    let s = activate(
        &s,
        P0,
        id,
        i,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    )
    .unwrap();
    assert!(s.find_in_graveyard(P0, card).is_none(), "exiled as a cost");
    (resolve_top(&s), bears)
}

fn scavenged_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

#[test]
fn thrashing_mossdog_has_reach_and_scavenges_three_counters() {
    let (s, bears) = scavenge_onto_bears(&THRASHING_MOSSDOG, &[(ManaType::Green, 6)]);
    assert_eq!(scavenged_counters(&s, bears), 3);
    let me = Scenario::new()
        .battlefield(P0, &[THRASHING_MOSSDOG])
        .build();
    let id = me.find_on_battlefield(P0, &THRASHING_MOSSDOG).unwrap();
    assert!(me.has_keyword(id, Keyword::Reach));
}

// ----- Maze creatures, Gatekeepers and tricks -----

#[test]
fn kraul_warrior_pumps_plus_three_plus_three() {
    let s = Scenario::new()
        .battlefield(P0, &[KRAUL_WARRIOR])
        .mana(P0, ManaType::Green, 6)
        .build();
    let me = s.find_on_battlefield(P0, &KRAUL_WARRIOR).unwrap();
    let i = ability_index(&s, me, "+3/+3");
    let s = resolve_top(&activate(&s, P0, me, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(me), s.toughness(me)), (Some(5), Some(5)));
}

#[test]
fn maze_behemoth_gives_trample_to_your_multicolored_creatures_only() {
    let s = Scenario::new()
        .battlefield(P0, &[MAZE_BEHEMOTH, CARTEL_ARISTOCRAT, GRIZZLY_BEARS])
        .battlefield(P1, &[CARTEL_ARISTOCRAT])
        .build();
    let id = |p: PlayerId, c: &OracleId| s.find_on_battlefield(p, c).unwrap();
    assert!(s.has_keyword(id(P0, &MAZE_BEHEMOTH), Keyword::Trample));
    assert!(s.has_keyword(id(P0, &CARTEL_ARISTOCRAT), Keyword::Trample));
    assert!(!s.has_keyword(id(P0, &GRIZZLY_BEARS), Keyword::Trample));
    assert!(!s.has_keyword(id(P1, &CARTEL_ARISTOCRAT), Keyword::Trample));
}

#[test]
fn mending_touch_regenerates_the_creature() {
    let s = Scenario::new()
        .hand(P0, &[MENDING_TOUCH, MURDER])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Black, 3)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MENDING_TOUCH,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let bears = s
        .find_on_battlefield(P1, &GRIZZLY_BEARS)
        .expect("regenerated");
    assert!(s.object(bears).unwrap().tapped);
}

/// Mutant's Prey with the given counters on P0's Bears; P1 has a Hill Giant
/// and P0 a Llanowar Elves. Returns the state with the spell cast on
/// (`mine`, `theirs`) when the targets are legal.
fn mutants_prey_position(counter: bool) -> GameState {
    let mut sc = Scenario::new()
        .hand(P0, &[MUTANTS_PREY])
        .mana(P0, ManaType::Green, 1)
        .battlefield(P0, &[GRIZZLY_BEARS, LLANOWAR_ELVES])
        .battlefield(P1, &[HILL_GIANT]);
    if counter {
        sc = sc.counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1);
    }
    sc.build()
}

#[test]
fn mutants_prey_makes_a_countered_creature_fight() {
    let s = mutants_prey_position(true);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MUTANTS_PREY,
        vec![Target::Object(bears), Target::Object(giant)],
        Payment::from_pool(),
    ));
    // The 3/3 Bears deal 3 to the Giant, which kills it and dies to 3.
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

#[test]
fn mutants_prey_needs_a_counter_and_an_opposing_second_target() {
    let s = mutants_prey_position(false);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &MUTANTS_PREY,
            vec![Target::Object(bears), Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = mutants_prey_position(true);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &MUTANTS_PREY,
            vec![Target::Object(bears), Target::Object(elves)],
            Payment::from_pool()
        )
        .is_err()
    );
}

#[test]
fn mutants_prey_does_nothing_if_a_target_is_illegal_on_resolution() {
    let s = Scenario::new()
        .hand(P0, &[MUTANTS_PREY, MURDER])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Black, 3)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = cast(
        &s,
        P0,
        &MUTANTS_PREY,
        vec![Target::Object(bears), Target::Object(giant)],
        Payment::from_pool(),
    );
    // The Bears die in response: neither creature deals or is dealt damage.
    let s = resolve_top(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.object(giant).unwrap().damage, 0);
}

#[test]
fn phytoburst_gives_plus_five_plus_five() {
    let s = Scenario::new()
        .hand(P0, &[PHYTOBURST])
        .mana(P0, ManaType::Green, 2)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PHYTOBURST,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(7), Some(7)));
    // A sorcery: not on the opponent's turn.
    let s = Scenario::new()
        .hand(P0, &[PHYTOBURST])
        .mana(P0, ManaType::Green, 2)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .active_player(P1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &PHYTOBURST,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Casts Saruli Gatekeepers with `gates` in play.
fn saruli_with(gates: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .hand(P0, &[SARULI_GATEKEEPERS])
        .mana(P0, ManaType::Green, 4)
        .battlefield(P0, gates)
        .build();
    resolve_stack(&resolve_top(&cast(
        &s,
        P0,
        &SARULI_GATEKEEPERS,
        vec![],
        Payment::from_pool(),
    )))
}

#[test]
fn saruli_gatekeepers_gains_seven_with_two_gates() {
    assert_eq!(
        saruli_with(&[AZORIUS_GUILDGATE, BOROS_GUILDGATE])
            .player(P0)
            .life,
        27
    );
    assert_eq!(saruli_with(&[AZORIUS_GUILDGATE]).player(P0).life, 20);
}

#[test]
fn skylasher_has_flash_reach_and_cant_be_countered() {
    let s = Scenario::new().battlefield(P0, &[SKYLASHER]).build();
    let me = s.find_on_battlefield(P0, &SKYLASHER).unwrap();
    assert!(s.has_keyword(me, Keyword::Reach));
    // Flash: cast during the opponent's turn, with a Counterspell in reply.
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[SKYLASHER])
        .mana(P0, ManaType::Green, 2)
        .hand(P1, &[COUNTERSPELL])
        .mana(P1, ManaType::Blue, 2)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let s = cast(&s, P0, &SKYLASHER, vec![], Payment::from_pool());
    let spell = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &COUNTERSPELL,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    );
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P0, &SKYLASHER).is_some());
}

#[test]
fn skylasher_has_protection_from_blue() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SKYLASHER, GRIZZLY_BEARS])
        .hand(P1, &[UNSUMMON])
        .mana(P1, ManaType::Blue, 1)
        .build();
    let me = s.find_on_battlefield(P0, &SKYLASHER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P1,
            &UNSUMMON,
            vec![Target::Object(me)],
            Payment::from_pool()
        )
        .is_err()
    );
    assert!(
        try_cast(
            &s,
            P1,
            &UNSUMMON,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_ok()
    );
}
