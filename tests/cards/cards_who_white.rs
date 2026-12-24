//! Behaviour tests for the white Doctor Who (WHO) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn time() -> CounterKind {
    CounterKind::time()
}

/// The time counters on `id`.
fn time_on(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).map_or(0, |o| o.counter(&time()))
}

fn named_permanents(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

fn obj(id: ObjectId) -> Vec<Target> {
    vec![Target::Object(id)]
}

/// P0 suspends the card in their hand from the pool.
fn suspend(s: &GameState, card: &OracleId) -> GameState {
    let id = s.find_in_hand(P0, card).unwrap();
    act(
        s,
        GameAction::suspend(P0, id)
            .payment(Payment::from_pool())
            .build(),
    )
}

fn convoking(ids: Vec<ObjectId>) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Convoke(ids)],
        ..Payment::from_pool()
    }
}

/// Answers a chapter's or trigger's target question and resolves it.
fn target_and_resolve(s: &GameState, target: ObjectId) -> GameState {
    resolve_top(&choose_targets(s, P0, obj(target)))
}

/// Rose Tyler: "gets +1/+1 for each time counter on it. ... Whenever Rose
/// Tyler attacks, put a time counter on it for each suspended card you own
/// and each other permanent you control with a time counter on it."
#[test]
fn rose_tyler() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[ROSE_TYLER, FOUR_KNOCKS])
        .counters(P0, &ROSE_TYLER, time(), 2)
        .counters(P0, &FOUR_KNOCKS, time(), 3)
        .battlefield(P1, &[CRACK_IN_TIME])
        .counters(P1, &CRACK_IN_TIME, time(), 3)
        .hand(P0, &[ATRAXI_WARDEN])
        .build();
    let rose = bf(&s, P0, &ROSE_TYLER);
    assert_eq!(pt(&s, rose), (4, 4));
    let s = suspend(&s, &ATRAXI_WARDEN);
    let s = to_declare_attackers(&s);
    let s = resolve_top(&attack(&s, P0, &[rose], P1));
    // The Warden and Four Knocks; not herself, nor the opponent's.
    assert_eq!(time_on(&s, rose), 4);
    assert_eq!(pt(&s, rose), (6, 6));
}

/// Sarah Jane Smith: "Whenever you cast a historic spell, investigate. This
/// ability triggers only once each turn."
#[test]
fn sarah_jane_smith() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[SARAH_JANE_SMITH])
        .hand(P0, &[GRIZZLY_BEARS, ORNITHOPTER, HISTORY_OF_BENALIA])
        .build();
    let s = play(&s, P0, &GRIZZLY_BEARS, vec![]);
    assert!(s.stack.is_empty(), "not historic");
    let s = cast(&s, P0, &ORNITHOPTER, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2);
    let s = resolve_stack(&s);
    assert_eq!(named_permanents(&s, P0, "Clue Token").len(), 1);
    let s = cast(&s, P0, &HISTORY_OF_BENALIA, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1, "once each turn");
}

/// Astrid Peth: a Food as she enters and attacks; she explores whenever a
/// Clue or Food is sacrificed.
#[test]
fn astrid_peth() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[ASTRID_PETH])
        .library(P0, &[FOREST, GRIZZLY_BEARS])
        .build();
    let s = resolve_stack(&cast(&s, P0, &ASTRID_PETH, vec![], Payment::from_pool()));
    let astrid = bf(&s, P0, &ASTRID_PETH);
    let food = named_permanents(&s, P0, "Food Token");
    assert_eq!(food.len(), 1);
    let eat = |s: &GameState, food: ObjectId| {
        let i = ability_index(s, food, "You gain 3 life");
        activate(s, P0, food, i, vec![], Payment::from_pool()).unwrap()
    };
    // A land goes to hand.
    let s = eat(&s, food[0]);
    assert_eq!(s.stack.len(), 2);
    let s = resolve_stack(&s);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(pt(&s, astrid), (2, 2));

    let s = plenty(Scenario::new().step(Step::DeclareAttackers), P0)
        .battlefield(P0, &[ASTRID_PETH])
        .library(P0, &[GRIZZLY_BEARS])
        .build();
    let astrid = bf(&s, P0, &ASTRID_PETH);
    let s = resolve_top(&attack(&s, P0, &[astrid], P1));
    let food = named_permanents(&s, P0, "Food Token");
    assert_eq!(food.len(), 1);
    // A nonland card: a counter, and it may go to the graveyard.
    let s = resolve_stack(&eat(&s, food[0]));
    assert_eq!(pt(&s, astrid), (3, 3));
    assert!(s.pending.is_some(), "the graveyard or back on top");
}

/// Astrid Peth: another artifact sacrificed is no Clue or Food.
#[test]
fn astrid_peth_ignores_other_artifacts() {
    let s = Scenario::new()
        .battlefield(P0, &[ASTRID_PETH, ATOG, ORNITHOPTER])
        .library(P0, &[FOREST])
        .build();
    let atog = bf(&s, P0, &ATOG);
    let s = activate(
        &s,
        P0,
        atog,
        0,
        vec![],
        sacrificing(bf(&s, P0, &ORNITHOPTER)),
    )
    .unwrap();
    assert_eq!(s.stack.len(), 1);
}

/// Atraxi Warden: exiles up to one tapped creature; suspend 5—{1}{W}.
#[test]
fn atraxi_warden() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[ATRAXI_WARDEN])
        .battlefield(P1, &[HILL_GIANT])
        .battlefield_tapped(P1, &[GRIZZLY_BEARS])
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let suspended = suspend(&s, &ATRAXI_WARDEN);
    assert_eq!(time_on(&suspended, exiled(&suspended, &ATRAXI_WARDEN)), 5);
    let s = play(&s, P0, &ATRAXI_WARDEN, vec![]);
    let untapped = GameAction::ChooseTargets {
        player: P0,
        targets: obj(giant),
    };
    assert!(apply(&s, untapped, &ApplyFlags::NONE).is_err(), "untapped");
    let none = resolve_top(&choose_targets(&s, P0, vec![]));
    assert!(none.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    let s = target_and_resolve(&s, bears);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    exiled(&s, &GRIZZLY_BEARS);
}

/// Banish to Another Universe: affinity for historic permanents (each
/// counted once), and exiles until it leaves.
#[test]
fn banish_to_another_universe() {
    let position = |white: u32, colorless: u32| {
        Scenario::new()
            .battlefield(
                P0,
                &[ORNITHOPTER, HISTORY_OF_BENALIA, ROSE_TYLER, GRIZZLY_BEARS],
            )
            .battlefield(P1, &[SOL_RING, HILL_GIANT, FOREST])
            .hand(P0, &[BANISH_TO_ANOTHER_UNIVERSE])
            .hand(P1, &[DISENCHANT])
            .mana(P1, ManaType::White, 2)
            .mana(P0, ManaType::White, white)
            .mana(P0, ManaType::Colorless, colorless)
            .build()
    };
    // {4}{W} less three: an artifact, a Saga and a legendary creature.
    let card = &BANISH_TO_ANOTHER_UNIVERSE;
    let short = position(1, 0);
    assert!(try_cast(&short, P0, card, vec![], Payment::from_pool()).is_err());
    let s = play(&position(1, 1), P0, card, vec![]);
    let giant = bf(&s, P1, &HILL_GIANT);
    let land = GameAction::ChooseTargets {
        player: P0,
        targets: obj(bf(&s, P1, &FOREST)),
    };
    assert!(apply(&s, land, &ApplyFlags::NONE).is_err(), "nonland");
    let s = target_and_resolve(&s, giant);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    let banish = bf(&s, P0, card);
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&cast(
        &s,
        P1,
        &DISENCHANT,
        obj(banish),
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

/// Barbara Wright: a Saga you control enters with the chosen number of
/// lore counters, its skipped chapters not triggering; an opponent's
/// doesn't.
#[test]
fn barbara_wright() {
    let lore = |s: &GameState, p: PlayerId| {
        let saga = bf(s, p, &HISTORY_OF_BENALIA);
        s.object(saga).unwrap().counter(&CounterKind::lore())
    };
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[BARBARA_WRIGHT])
        .hand(P0, &[HISTORY_OF_BENALIA])
        .build();
    let s = play(&s, P0, &HISTORY_OF_BENALIA, vec![]);
    assert!(s.pending.is_some(), "the chapter is chosen");
    let three = option(&s, P0, 3);
    assert_eq!(lore(&three, P0), 3);
    assert_eq!(three.stack.len(), 1, "only III");
    let two = option(&s, P0, 2);
    assert_eq!(lore(&two, P0), 2);
    let two = resolve_stack(&two);
    assert_eq!(named_permanents(&two, P0, "Knight Token").len(), 1);

    let s = plenty(Scenario::new().active_player(P1), P1)
        .battlefield(P0, &[BARBARA_WRIGHT])
        .hand(P1, &[HISTORY_OF_BENALIA])
        .build();
    let s = play(&s, P1, &HISTORY_OF_BENALIA, vec![]);
    assert!(s.pending.is_none());
    assert_eq!(lore(&s, P1), 1);
}

/// Crack in Time: exiles as it enters and at each of your first main
/// phases, all until it leaves (its last time counter gone).
#[test]
fn crack_in_time() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[CRACK_IN_TIME])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = play(&s, P0, &CRACK_IN_TIME, vec![]);
    let crack = bf(&s, P0, &CRACK_IN_TIME);
    assert_eq!(time_on(&s, crack), 3);
    let s = target_and_resolve(&s, bears);
    exiled(&s, &GRIZZLY_BEARS);
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    assert_eq!(s.turn.step, Step::PrecombatMain);
    assert_eq!(time_on(&s, crack), 2);
    let s = target_and_resolve(&s, giant);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    let s = advance_until(&s, |s| s.find_on_battlefield(P0, &CRACK_IN_TIME).is_none());
    assert_eq!((s.turn.number, s.turn.step), (7, Step::Upkeep));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Crisis of Conscience: all tokens, or all nonland, nontoken permanents.
#[test]
fn crisis_of_conscience() {
    let token = CardDefinition::creature_token("Test", &[], &["Beast"], 3, 3);
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[CRISIS_OF_CONSCIENCE])
        .battlefield(P0, &[FOREST, ORNITHOPTER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .permanent(P1, token)
        .build();
    let names = |mode: usize| {
        let s = resolve_top(&cast_mode(
            &s,
            P0,
            &CRISIS_OF_CONSCIENCE,
            vec![],
            Payment::from_pool(),
            Some(mode),
        ));
        let mut names: Vec<String> = s.permanents().map(|o| o.card.name.clone()).collect();
        names.sort();
        names
    };
    assert_eq!(names(0), ["Forest", "Grizzly Bears", "Ornithopter"]);
    assert_eq!(names(1), ["Forest", "Test"]);
}

/// Everybody Lives!: every creature and player is protected; no life is
/// lost, paid, and nobody loses or wins this turn.
#[test]
fn everybody_lives() {
    let s = plenty(plenty(Scenario::new(), P0), P1)
        .hand(
            P0,
            &[EVERYBODY_LIVES, LIGHTNING_BOLT, LAVA_SPIKE, WRATH_OF_GOD],
        )
        .hand(P1, &[LIGHTNING_BOLT])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .life(P0, 1)
        .build();
    let s = play(&s, P0, &EVERYBODY_LIVES, vec![]);
    let giant = bf(&s, P1, &HILL_GIANT);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let bolt = |s: &GameState, p: PlayerId, t: Target| {
        try_cast(s, p, &LIGHTNING_BOLT, vec![t], Payment::from_pool())
    };
    assert!(bolt(&s, P0, Target::Object(giant)).is_err(), "hexproof");
    assert!(bolt(&s, P0, Target::Player(P1)).is_err(), "hexproof player");
    // One's own.
    let s = resolve_top(&bolt(&s, P0, Target::Player(P0)).unwrap());
    assert_eq!(s.player(P0).life, 1, "no life lost");
    let their_turn = act(&s, GameAction::pass(P0));
    assert!(bolt(&their_turn, P1, Target::Player(P0)).is_err());
    let s = play(&s, P0, &WRATH_OF_GOD, vec![]);
    assert!(s.object(giant).unwrap().is_on_battlefield());
    assert!(s.object(bears).unwrap().is_on_battlefield());
}

/// Everybody Lives!: with 0 life a player stays in the game this turn, and
/// loses once it's over.
#[test]
fn everybody_lives_for_this_turn() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[EVERYBODY_LIVES, ANCESTRAL_RECALL])
        .unknown_library(P1, 3)
        .build();
    let s = play(&s, P0, &EVERYBODY_LIVES, vec![]);
    // Three draws from an empty library.
    let s = play(&s, P0, &ANCESTRAL_RECALL, vec![Target::Player(P0)]);
    let s = act(&s, GameAction::pass(P0));
    assert!(!s.is_finished(), "nobody loses this turn");
}

/// Everything Comes to Dust: spares creatures sharing a creature type with
/// one that convoked it; every artifact and enchantment goes, creatures
/// among them.
#[test]
fn everything_comes_to_dust() {
    let position = || {
        plenty(Scenario::new(), P0)
            .hand(P0, &[EVERYTHING_COMES_TO_DUST])
            .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT, SOL_RING, FOREST])
            .battlefield(
                P1,
                &[BEAR_CUB, SAVANNAH_LIONS, ORNITHOPTER, HISTORY_OF_BENALIA],
            )
            .build()
    };
    let left = |s: &GameState| {
        let mut names: Vec<String> = s.permanents().map(|o| o.card.name.clone()).collect();
        names.sort();
        names
    };
    let s = position();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let card = &EVERYTHING_COMES_TO_DUST;
    let s = resolve_top(&cast(&s, P0, card, vec![], convoking(vec![bears])));
    assert_eq!(left(&s), ["Bear Cub", "Forest", "Grizzly Bears"]);
    let s = play(&position(), P0, card, vec![]);
    assert_eq!(left(&s), ["Forest"], "nothing convoked it");
}

/// Four Knocks: vanishing 4; a card at each of your first main phases.
#[test]
fn four_knocks() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[FOUR_KNOCKS])
        .unknown_library(P0, 20)
        .unknown_library(P1, 20)
        .build();
    let s = play(&s, P0, &FOUR_KNOCKS, vec![]);
    assert_eq!(time_on(&s, bf(&s, P0, &FOUR_KNOCKS)), 4);
    assert!(s.stack.is_empty());
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain && !s.stack.is_empty()
    });
    assert_eq!(s.player(P0).hand.len(), 1, "the draw step's");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 2);
    let s = advance_until(&s, |s| s.find_on_battlefield(P0, &FOUR_KNOCKS).is_none());
    assert_eq!((s.turn.number, s.turn.step), (9, Step::Upkeep));
}

/// The Girl in the Fireplace: I, a Human Noble that takes no damage and
/// vanishes; II, a Horse giving Doctors horsemanship.
#[test]
fn the_girl_in_the_fireplace() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[THE_GIRL_IN_THE_FIREPLACE, LIGHTNING_BOLT])
        .battlefield(P0, &[THE_NINTH_DOCTOR, GRIZZLY_BEARS])
        .battlefield(P1, &[THE_EIGHTH_DOCTOR])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let s = resolve_stack(&cast(
        &s,
        P0,
        &THE_GIRL_IN_THE_FIREPLACE,
        vec![],
        Payment::from_pool(),
    ));
    let noble = named_permanents(&s, P0, "Human Noble Token")[0];
    assert_eq!(time_on(&s, noble), 3);
    let s = play(&s, P0, &LIGHTNING_BOLT, obj(noble));
    assert_eq!(s.object(noble).unwrap().damage, 0);
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && !named_permanents(s, P0, "Horse Token").is_empty()
    });
    let doctor = bf(&s, P0, &THE_NINTH_DOCTOR);
    assert!(s.has_keyword(doctor, Keyword::Horsemanship));
    let theirs = bf(&s, P1, &THE_EIGHTH_DOCTOR);
    assert!(!s.has_keyword(theirs, Keyword::Horsemanship));
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(!s.has_keyword(bears, Keyword::Horsemanship));
}

/// The Girl in the Fireplace, III: each of your creatures' combat damage to
/// a player this turn has you time travel.
#[test]
fn the_girl_in_the_fireplace_time_travels() {
    let s = at_upkeep_of(
        Scenario::new()
            .battlefield(P0, &[THE_GIRL_IN_THE_FIREPLACE, FOUR_KNOCKS, GRIZZLY_BEARS])
            .counters(P0, &THE_GIRL_IN_THE_FIREPLACE, CounterKind::lore(), 1)
            .counters(P0, &FOUR_KNOCKS, time(), 5),
        P0,
    );
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(
        s.find_on_battlefield(P0, &THE_GIRL_IN_THE_FIREPLACE)
            .is_none(),
        "sacrificed after III"
    );
    let knocks = bf(&s, P0, &FOUR_KNOCKS);
    assert_eq!(time_on(&s, knocks), 4);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = hit_unblocked(&s, bears);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![knocks]);
    let s = if s.pending.is_some() { keep_all(&s) } else { s };
    assert_eq!(time_on(&s, knocks), 5);
}

/// Ian Chesterton: a Saga spell you cast may be replicated for its mana
/// cost; the copy becomes a token.
#[test]
fn ian_chesterton() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[IAN_CHESTERTON])
        .hand(P0, &[HISTORY_OF_BENALIA, SOL_RING])
        .build();
    let mut paid = Payment::from_pool();
    paid.additional = vec![AdditionalCost::Replicate {
        instance: 0,
        times: 1,
    }];
    assert!(try_cast(&s, P0, &SOL_RING, vec![], paid.clone()).is_err());
    let before: u32 = 54;
    let s = cast(&s, P0, &HISTORY_OF_BENALIA, vec![], paid);
    assert_eq!(
        s.player(P0).mana_pool.total(),
        before - 6,
        "{{1}}{{W}}{{W}} twice"
    );
    let s = resolve_stack(&s);
    let sagas = named_permanents(&s, P0, "History of Benalia");
    assert_eq!(sagas.len(), 2);
    let tokens = sagas
        .iter()
        .filter(|id| s.object(**id).unwrap().card.is_token)
        .count();
    assert_eq!(tokens, 1);
    assert_eq!(named_permanents(&s, P0, "Knight Token").len(), 2);
}

/// Jo Grant: historic cards in your hand have cycling {2}{W}; each card
/// cycled puts a +1/+1 counter on Jo.
#[test]
fn jo_grant() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[JO_GRANT])
        .hand(
            P0,
            &[SOL_RING, HISTORY_OF_BENALIA, ROSE_TYLER, GRIZZLY_BEARS],
        )
        .hand(P1, &[SOL_RING])
        .unknown_library(P0, 5)
        .build();
    let jo = bf(&s, P0, &JO_GRANT);
    let has = |p: PlayerId, card: &OracleId| {
        let id = s.find_in_hand(p, card).unwrap();
        s.ability_list(id)
            .iter()
            .any(|a| matches!(a, Ability::Cycling { .. }))
    };
    assert!(has(P0, &HISTORY_OF_BENALIA));
    assert!(has(P0, &ROSE_TYLER));
    assert!(!has(P0, &GRIZZLY_BEARS));
    assert!(!has(P1, &SOL_RING), "in your hand");
    let s = cycle(&s, P0, &SOL_RING);
    assert_eq!(s.player(P0).mana_pool.total(), 51);
    let s = resolve_stack(&s);
    assert_eq!(pt(&s, jo), (4, 3));
    assert_eq!(s.player(P0).hand.len(), 4);
}

/// The Night of the Doctor: I destroys all creatures; II returns a
/// legendary creature card with the counter you choose.
#[test]
fn the_night_of_the_doctor() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[THE_NIGHT_OF_THE_DOCTOR])
        .battlefield(P0, &[ROSE_TYLER, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let s = resolve_stack(&cast(
        &s,
        P0,
        &THE_NIGHT_OF_THE_DOCTOR,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.permanents().all(|o| !o.card.is_creature()));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let rose = s.find_in_graveyard(P0, &ROSE_TYLER).unwrap();
    let not_legendary = GameAction::ChooseTargets {
        player: P0,
        targets: obj(bears),
    };
    assert!(apply(&s, not_legendary, &ApplyFlags::NONE).is_err());
    let s = target_and_resolve(&s, rose);
    for (i, keyword) in [Keyword::FirstStrike, Keyword::Vigilance, Keyword::Lifelink]
        .into_iter()
        .enumerate()
    {
        let s = option(&s, P0, i);
        let rose = bf(&s, P0, &ROSE_TYLER);
        assert!(s.has_keyword(rose, keyword), "{keyword:?}");
        assert!(
            s.find_on_battlefield(P0, &THE_NIGHT_OF_THE_DOCTOR)
                .is_none()
        );
    }
}

/// Peri Brown: the first historic spell each turn has convoke, whatever was
/// cast before it; the second doesn't.
#[test]
fn peri_brown() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[PERI_BROWN, GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[BEAR_CUB, SOL_RING, MIND_STONE])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P0, &HILL_GIANT);
    let convoke = |s: &GameState, card: &OracleId, with: ObjectId| {
        try_cast(s, P0, card, vec![], convoking(vec![with]))
    };
    assert!(convoke(&s, &BEAR_CUB, bears).is_err(), "not historic");
    let s = play(&s, P0, &BEAR_CUB, vec![]);
    let s = resolve_stack(&convoke(&s, &SOL_RING, bears).unwrap());
    assert!(s.object(bears).unwrap().tapped);
    assert!(convoke(&s, &MIND_STONE, giant).is_err(), "the second");
}

/// Romana II: a tapped copy of a token that entered this turn, anyone's.
#[test]
fn romana_ii() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[ROMANA_II])
        .permanent(
            P0,
            CardDefinition::creature_token("Old", &[], &["Beast"], 3, 3),
        )
        .hand(P0, &[RAISE_THE_ALARM])
        .build();
    let old = named_permanents(&s, P0, "Old")[0];
    let ability = "copy of target token";
    assert!(use_ability(&s, P0, &ROMANA_II, ability, obj(old)).is_err());
    let s = play(&s, P0, &RAISE_THE_ALARM, vec![]);
    let soldiers = named_permanents(&s, P0, "Soldier Token");
    let s = resolve_top(&use_ability(&s, P0, &ROMANA_II, ability, obj(soldiers[0])).unwrap());
    let now = named_permanents(&s, P0, "Soldier Token");
    assert_eq!(now.len(), 3);
    let new = now.iter().find(|id| !soldiers.contains(id)).unwrap();
    assert!(s.object(*new).unwrap().tapped);
    let romana = bf(&s, P0, &ROMANA_II);
    assert!(s.has_keyword(romana, Keyword::Vigilance));
    assert!(
        s.characteristics(romana)
            .unwrap()
            .subtypes
            .contains(&"Time Lord".to_string()),
        "one creature type"
    );
}

/// Tegan Jovanka: an attacking historic creature gets +1/+1 and
/// indestructible.
#[test]
fn tegan_jovanka() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[TEGAN_JOVANKA, ORNITHOPTER, GRIZZLY_BEARS, ROSE_TYLER])
        .build();
    let thopter = bf(&s, P0, &ORNITHOPTER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let rose = bf(&s, P0, &ROSE_TYLER);
    let s = attack(&s, P0, &[thopter, bears], P1);
    for not in [bears, rose] {
        let action = GameAction::ChooseTargets {
            player: P0,
            targets: obj(not),
        };
        assert!(apply(&s, action, &ApplyFlags::NONE).is_err());
    }
    let s = target_and_resolve(&s, thopter);
    assert_eq!(pt(&s, thopter), (1, 3));
    assert!(s.has_keyword(thopter, Keyword::Indestructible));
}

/// The War Games I-III: each player's three tapped Warriors, goaded by you
/// while the Saga stays; a +1/+1 counter on each Warrior.
#[test]
fn the_war_games() {
    let s = plenty(plenty(Scenario::new(), P0), P1)
        .hand(P0, &[THE_WAR_GAMES])
        .hand(P1, &[DISENCHANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let s = resolve_stack(&cast(&s, P0, &THE_WAR_GAMES, vec![], Payment::from_pool()));
    let warriors: Vec<ObjectId> = [P0, P1]
        .iter()
        .flat_map(|p| named_permanents(&s, *p, "Warrior Token"))
        .collect();
    assert_eq!(warriors.len(), 6);
    assert!(warriors.iter().all(|id| s.object(*id).unwrap().tapped));
    assert!(warriors.iter().all(|id| s.goaders(*id) == vec![P0]));
    assert!(s.goaders(bf(&s, P1, &GRIZZLY_BEARS)).is_empty());
    // Destroyed: no longer goaded.
    let saga = bf(&s, P0, &THE_WAR_GAMES);
    let gone = act(&s, GameAction::pass(P0));
    let gone = resolve_top(&cast(
        &gone,
        P1,
        &DISENCHANT,
        obj(saga),
        Payment::from_pool(),
    ));
    assert!(warriors.iter().all(|id| gone.goaders(*id).is_empty()));
    // P1's turn: theirs attack P0's side of the table; run past it by hand.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(
        try_declare_attack(&s, P1, &[], P0).is_err(),
        "a goaded creature attacks if able"
    );
}

/// The War Games II and IV: counters on every Warrior creature; exiling a
/// nontoken creature exiles all Warriors, declining nothing.
#[test]
fn the_war_games_exiles_all_warriors() {
    let warrior = || CardDefinition::creature_token("Test Warrior", &[], &["Warrior"], 1, 1);
    let position = |lore: u32| {
        at_upkeep_of(
            Scenario::new()
                .battlefield(P0, &[THE_WAR_GAMES, GRIZZLY_BEARS])
                .counters(P0, &THE_WAR_GAMES, CounterKind::lore(), lore)
                .permanent(P0, warrior())
                .permanent(P1, warrior()),
            P0,
        )
    };
    let chapter = |s: &GameState| {
        advance_until(s, |s| {
            s.turn.step == Step::PrecombatMain && !s.stack.is_empty()
        })
    };
    let s = resolve_top(&chapter(&position(0)));
    for p in [P0, P1] {
        assert_eq!(pt(&s, named_permanents(&s, p, "Test Warrior")[0]), (2, 2));
    }
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (2, 2));

    let s = resolve_top(&chapter(&position(2)));
    assert!(s.pending.is_some());
    let no = resolve_stack(&option(&s, P0, 1));
    assert_eq!(named_permanents(&no, P1, "Test Warrior").len(), 1);
    assert!(no.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    let yes = option(&s, P0, 0);
    exiled(&yes, &GRIZZLY_BEARS);
    assert_eq!(yes.stack.len(), 1, "a reflexive trigger");
    let yes = resolve_top(&yes);
    for p in [P0, P1] {
        assert!(named_permanents(&yes, p, "Test Warrior").is_empty());
    }
}

/// The Wedding of River Song: each draws two and may exile a nonland card
/// from hand with its mana value in time counters, suspended; then you time
/// travel.
#[test]
fn the_wedding_of_river_song() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[THE_WEDDING_OF_RIVER_SONG, HILL_GIANT, FOREST])
        .hand(P1, &[ORNITHOPTER])
        .library(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .library(P1, &[SAVANNAH_LIONS, ISLAND])
        .build();
    let card = &THE_WEDDING_OF_RIVER_SONG;
    let s = play(&s, P0, card, vec![Target::Player(P1)]);
    assert_eq!(s.player(P0).hand.len(), 4);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let land = GameAction::ChooseObjects {
        player: P0,
        objects: vec![forest],
    };
    assert!(apply(&s, land, &ApplyFlags::NONE).is_err(), "nonland");
    let s = choose(&s, P0, vec![s.find_in_hand(P0, &HILL_GIANT).unwrap()]);
    assert_eq!(time_on(&s, exiled(&s, &HILL_GIANT)), 4);
    // The opponent's draw, and their choice.
    assert_eq!(s.player(P1).hand.len(), 3);
    let none = choose(&s, P1, vec![]);
    assert_eq!(exiled_owned_by(&none, P1).len(), 0);
    let s = choose(&s, P1, vec![s.find_in_hand(P1, &SAVANNAH_LIONS).unwrap()]);
    let giant = exiled(&s, &HILL_GIANT);
    let lions = exiled(&s, &SAVANNAH_LIONS);
    assert_eq!(time_on(&s, lions), 1);
    // Time travel reaches only your own suspended card.
    let theirs = GameAction::ChooseObjects {
        player: P0,
        objects: vec![lions],
    };
    assert!(apply(&s, theirs, &ApplyFlags::NONE).is_err());
    let s = choose(&s, P0, vec![]);
    let s = choose(&s, P0, vec![giant]);
    assert_eq!(time_on(&s, giant), 3);
    let suspended = |id| {
        s.objects_matching(&ObjectFilter::suspended(), P0, None)
            .contains(&id)
    };
    assert!(suspended(giant) && suspended(lions));
}

/// The Wedding of River Song: a card with mana value 0 gains suspend with
/// no time counters; a card that has suspend keeps its own.
#[test]
fn the_wedding_of_river_song_with_mana_value_zero() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[THE_WEDDING_OF_RIVER_SONG, ORNITHOPTER])
        .unknown_library(P0, 2)
        .hand(P1, &[ATRAXI_WARDEN])
        .unknown_library(P1, 2)
        .build();
    let card = &THE_WEDDING_OF_RIVER_SONG;
    let s = play(&s, P0, card, vec![Target::Player(P1)]);
    let s = choose(&s, P0, vec![s.find_in_hand(P0, &ORNITHOPTER).unwrap()]);
    let s = choose(&s, P1, vec![s.find_in_hand(P1, &ATRAXI_WARDEN).unwrap()]);
    let thopter = exiled(&s, &ORNITHOPTER);
    let warden = exiled(&s, &ATRAXI_WARDEN);
    assert_eq!(time_on(&s, thopter), 0);
    assert_eq!(time_on(&s, warden), 6);
    let suspends = |id: ObjectId| {
        s.ability_list(id)
            .iter()
            .filter(|a| matches!(a, Ability::Suspend(_)))
            .count()
    };
    assert_eq!((suspends(thopter), suspends(warden)), (1, 1));
    assert!(s.pending.is_none(), "nothing to time travel");
}

/// Wilfred Mott: a time counter, then the top X cards, X the counters now.
#[test]
fn wilfred_mott() {
    let s = plenty(Scenario::new(), P1)
        .battlefield(P0, &[WILFRED_MOTT])
        .counters(P0, &WILFRED_MOTT, time(), 2)
        .library(P0, &[COLOSSAL_DREADMAW, GRIZZLY_BEARS, FOREST, BEAR_CUB])
        .unknown_library(P1, 10)
        .active_player(P1)
        .step(Step::End)
        .turn(2)
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .build();
    let wilfred = bf(&s, P0, &WILFRED_MOTT);
    let s = to_upkeep_trigger(&s);
    let looked = resolve_top(&s);
    assert_eq!(time_on(&looked, wilfred), 3);
    let pick = |s: &GameState, card: &OracleId| GameAction::ChooseObjects {
        player: P0,
        objects: vec![find_in_library(s, P0, card).unwrap()],
    };
    for not in [&COLOSSAL_DREADMAW, &FOREST, &BEAR_CUB] {
        let action = pick(&looked, not);
        assert!(apply(&looked, action, &ApplyFlags::NONE).is_err());
    }
    let done = act(&looked, pick(&looked, &GRIZZLY_BEARS));
    assert!(done.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    let next = find_in_library(&done, P0, &BEAR_CUB);
    assert_eq!(done.player(P0).library.first().copied(), next);
    assert_eq!(done.player(P0).library.len(), 3);
}

/// Wilfred Mott gone before his ability resolves: X is the time counters he
/// had when he left.
#[test]
fn wilfred_mott_last_known() {
    let s = Scenario::new()
        .battlefield(P0, &[WILFRED_MOTT, VISCERA_SEER])
        .counters(P0, &WILFRED_MOTT, time(), 2)
        .library(P0, &[COLOSSAL_DREADMAW, GRIZZLY_BEARS, SAVANNAH_LIONS])
        .unknown_library(P1, 10)
        .active_player(P1)
        .step(Step::End)
        .turn(2)
        .build();
    let s = to_upkeep_trigger(&s);
    let seer = bf(&s, P0, &VISCERA_SEER);
    let wilfred = bf(&s, P0, &WILFRED_MOTT);
    let s = activate(&s, P0, seer, 0, vec![], sacrificing(wilfred)).unwrap();
    let s = keep_all(&resolve_top(&s));
    let s = resolve_top(&s);
    let looked = |card: &OracleId| {
        let id = find_in_library(&s, P0, card).unwrap();
        let action = GameAction::ChooseObjects {
            player: P0,
            objects: vec![id],
        };
        apply(&s, action, &ApplyFlags::NONE).is_ok()
    };
    assert!(looked(&GRIZZLY_BEARS), "the second card");
    assert!(!looked(&SAVANNAH_LIONS), "the third");
}

/// One Alien, or X for its emerge cost, X the sacrificed creature's
/// toughness as it last existed.
#[test]
fn adipose_offspring() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[ADIPOSE_OFFSPRING])
        .battlefield(P0, &[HILL_GIANT])
        .counters(P0, &HILL_GIANT, CounterKind::PlusOnePlusOne, 1)
        .build();
    let aliens = |s: &GameState| named_permanents(s, P0, "Alien Token").len();
    let hard = resolve_stack(&cast(
        &s,
        P0,
        &ADIPOSE_OFFSPRING,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(aliens(&hard), 1);
    let emerge = Payment {
        alternative: Some(AlternativeCost::Emerge),
        additional: vec![AdditionalCost::Emerge(bf(&s, P0, &HILL_GIANT))],
        ..Payment::from_pool()
    };
    let s = resolve_stack(&cast(&s, P0, &ADIPOSE_OFFSPRING, vec![], emerge));
    assert_eq!(aliens(&s), 4, "a 4/4 as it was sacrificed");
}

/// The Pandorica with Hill Giant phased out (P1's), on P0's turn 1.
fn pandorica_holds_the_giant() -> (GameState, ObjectId, ObjectId) {
    let s = plenty(plenty(Scenario::new(), P0), P1)
        .battlefield(P0, &[THE_PANDORICA])
        .battlefield_tapped(P1, &[HILL_GIANT])
        .hand(P0, &[TWIDDLE])
        .hand(P1, &[DISENCHANT])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let box_ = bf(&s, P0, &THE_PANDORICA);
    let giant = bf(&s, P1, &HILL_GIANT);
    assert!(use_ability(&s, P0, &THE_PANDORICA, "phases out", obj(box_)).is_err());
    let s = resolve_top(&use_ability(&s, P0, &THE_PANDORICA, "phases out", obj(giant)).unwrap());
    (s, box_, giant)
}

fn is_out(s: &GameState, id: ObjectId) -> bool {
    s.object(id).is_some_and(|o| o.zone == Zone::PhasedOut)
}

/// The Pandorica: the permanent untaps, phases out and stays out through
/// its controller's untap step while the Pandorica stays tapped; it phases
/// in when the Pandorica untaps.
#[test]
fn the_pandorica() {
    let (s, box_, giant) = pandorica_holds_the_giant();
    assert!(is_out(&s, giant));
    assert!(!s.object(giant).unwrap().tapped);
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert!(is_out(&s, giant), "P1's untap step passed");
    // P0's untap step: the Pandorica may stay tapped.
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::UntapStep { .. })) || s.turn.number == 3
    });
    assert!(s.pending.is_some(), "whether to untap it is asked");
    let left_tapped = choose(&s, P0, vec![]);
    assert!(left_tapped.object(box_).unwrap().tapped);
    let later = advance_until(&left_tapped, |s| {
        s.turn.number == 4 && s.turn.step == Step::Upkeep
    });
    assert!(is_out(&later, giant));
    let s = choose(&s, P0, vec![box_]);
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && s.priority.is_some());
    assert!(is_out(&s, giant));
    assert_eq!(s.stack.len(), 1, "it became untapped");
    let s = resolve_top(&s);
    assert!(!is_out(&s, giant));
}

/// The Pandorica destroyed: the permanent phases in.
#[test]
fn the_pandorica_leaves() {
    let (s, box_, giant) = pandorica_holds_the_giant();
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&cast(&s, P1, &DISENCHANT, obj(box_), Payment::from_pool()));
    assert!(is_out(&s, giant));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(!is_out(&s, giant));
}

/// The Pandorica untapped, then tapped again before its delayed trigger
/// resolves: "for as long as" has ended (611.2b), so the permanent still
/// phases in.
#[test]
fn the_pandorica_untapped_and_tapped_again() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[THE_PANDORICA])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[TWIDDLE, TWIDDLE])
        .build();
    let box_ = bf(&s, P0, &THE_PANDORICA);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&use_ability(&s, P0, &THE_PANDORICA, "phases out", obj(giant)).unwrap());
    // 1, "you may"; then tap (0) or untap (1) it.
    let twiddle = |s: &GameState, tap_or_untap: usize| {
        option(
            &option(&play(s, P0, &TWIDDLE, obj(box_)), P0, 1),
            P0,
            tap_or_untap,
        )
    };
    let s = twiddle(&s, 1);
    assert!(!s.object(box_).unwrap().tapped);
    assert_eq!(s.stack.len(), 1);
    let s = twiddle(&s, 0);
    assert!(s.object(box_).unwrap().tapped);
    let s = resolve_top(&s);
    assert!(!is_out(&s, giant));
}

/// Everything Comes to Dust: a creature that convoked it and was sacrificed
/// before it resolved still counts, as it last existed (608.2h).
#[test]
fn everything_comes_to_dust_with_a_convoker_gone() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[EVERYTHING_COMES_TO_DUST])
        .battlefield(P0, &[GRIZZLY_BEARS, VISCERA_SEER])
        .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS])
        .library(P0, &[FOREST])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let seer = bf(&s, P0, &VISCERA_SEER);
    let card = &EVERYTHING_COMES_TO_DUST;
    let s = cast(&s, P0, card, vec![], convoking(vec![bears]));
    let s = activate(&s, P0, seer, 0, vec![], sacrificing(bears)).unwrap();
    let s = resolve_top(&keep_all(&resolve_top(&s)));
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some(), "a Bear");
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());
}

/// P0's Caves of Androzani, `chapter` (II or later) on the stack.
fn caves_of_androzani(scenario: Scenario, chapter: u32) -> GameState {
    let lore = CounterKind::lore();
    let s = at_upkeep_of(
        scenario
            .battlefield(P0, &[THE_CAVES_OF_ANDROZANI])
            // It starts with one.
            .counters(P0, &THE_CAVES_OF_ANDROZANI, lore, chapter - 2),
        P0,
    );
    advance_until(&s, |s| {
        s.turn.step == Step::PrecombatMain && !s.stack.is_empty()
    })
}

/// The Caves of Androzani I: two stun counters on each of up to two tapped
/// creatures.
#[test]
fn the_caves_of_androzani_stuns() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[THE_CAVES_OF_ANDROZANI])
        .battlefield_tapped(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let caves = &THE_CAVES_OF_ANDROZANI;
    let s = resolve_top(&cast(&s, P0, caves, vec![], Payment::from_pool()));
    let (giant, bears) = (bf(&s, P1, &HILL_GIANT), bf(&s, P1, &GRIZZLY_BEARS));
    let cub = GameAction::ChooseTargets {
        player: P0,
        targets: obj(bf(&s, P1, &BEAR_CUB)),
    };
    assert!(apply(&s, cub, &ApplyFlags::NONE).is_err(), "it's untapped");
    let both = vec![Target::Object(giant), Target::Object(bears)];
    let s = resolve_top(&choose_targets(&s, P0, both));
    let stun = CounterKind::Named("stun".into());
    for id in [giant, bears] {
        assert_eq!(s.object(id).unwrap().counter(&stun), 2);
    }
}

/// The Caves of Androzani II and III: for each permanent but Sagas, another
/// counter of a kind it has, or not.
#[test]
fn the_caves_of_androzani_adds_counters() {
    let s = caves_of_androzani(
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS, SOL_RING])
            .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
            .counters(P0, &GRIZZLY_BEARS, time(), 1)
            .counters(P0, &SOL_RING, time(), 2)
            .battlefield(P1, &[HILL_GIANT, BEAR_CUB])
            .counters(P1, &HILL_GIANT, CounterKind::PlusOnePlusOne, 1),
        2,
    );
    let (bears, ring) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &SOL_RING));
    let giant = bf(&s, P1, &HILL_GIANT);
    let saga = bf(&s, P0, &THE_CAVES_OF_ANDROZANI);
    let mut s = resolve_top(&s);
    let mut asked = vec![];
    while let Some(Decision::EffectChoice {
        choice: EffectChoice::CounterKind {
            object, options, ..
        },
        ..
    }) = &s.pending
    {
        let (object, none) = (*object, options.len());
        let time = options.iter().position(|k| *k == time()).unwrap_or(none);
        asked.push(object);
        // Time counters where there are some, nothing for the Giant.
        s = option(&s, P0, time);
    }
    asked.sort_unstable();
    let mut expected = vec![bears, ring, giant];
    expected.sort_unstable();
    assert_eq!(asked, expected, "not the Saga, nor the bare Cub");
    assert_eq!((time_on(&s, bears), time_on(&s, ring)), (2, 3));
    assert_eq!(pt(&s, bears), (3, 3));
    assert_eq!(pt(&s, giant), (4, 4));
    assert_eq!(s.object(saga).unwrap().counter(&CounterKind::lore()), 2);
}

/// The Caves of Androzani IV: a Doctor card, from the library to hand.
#[test]
fn the_caves_of_androzani_finds_a_doctor() {
    let s = caves_of_androzani(
        Scenario::new().library(P0, &[GRIZZLY_BEARS, THE_EIGHTH_DOCTOR, HILL_GIANT]),
        4,
    );
    let s = resolve_top(&s);
    let doctor = find_in_library(&s, P0, &THE_EIGHTH_DOCTOR).unwrap();
    let s = choose(&s, P0, vec![doctor]);
    assert!(s.find_in_hand(P0, &THE_EIGHTH_DOCTOR).is_some());
    assert!(s.find_on_battlefield(P0, &THE_CAVES_OF_ANDROZANI).is_none());
}

/// Trial of a Time Lord: three creatures exiled, then a vote. With more
/// votes for guilty their owner puts them on the bottom of their library, in
/// the order they choose; a tie isn't more votes, so they return as the Saga
/// leaves (ruling).
#[test]
fn trial_of_a_time_lord() {
    let accused = [GRIZZLY_BEARS, HILL_GIANT, SERRA_ANGEL];
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[TRIAL_OF_A_TIME_LORD])
        .battlefield(P1, &accused)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let ids = accused.clone().map(|c| bf(&s, P1, &c));
    let mut s = play(&s, P0, &TRIAL_OF_A_TIME_LORD, vec![]);
    for id in ids {
        s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::TriggerTargets { .. }))
        });
        s = target_and_resolve(&s, id);
        assert!(!s.battlefield.contains(&id));
    }
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::EffectChoice { .. }))
    });
    assert_eq!(s.pending.as_ref().unwrap().player(), P0, "you start");
    assert_eq!(queries::choice_labels(&s), ["innocent", "guilty"]);
    let vote = |mine: usize, theirs: usize| option(&option(&s, P0, mine), P1, theirs);

    let guilty = vote(1, 1);
    let order: Vec<ObjectId> = accused.iter().map(|c| exiled(&guilty, c)).collect();
    let guilty = act(
        &guilty,
        GameAction::ChooseObjects {
            player: P1,
            objects: order,
        },
    );
    let guilty = resolve_stack(&guilty);
    assert!(
        guilty
            .find_in_graveyard(P0, &TRIAL_OF_A_TIME_LORD)
            .is_some()
    );
    let library = &guilty.player(P1).library;
    for card in &accused {
        assert!(guilty.find_on_battlefield(P1, card).is_none());
        let id = find_in_library(&guilty, P1, card).unwrap();
        assert!(library[library.len() - 3..].contains(&id));
    }

    for (mine, theirs) in [(1, 0), (0, 0)] {
        let s = resolve_stack(&vote(mine, theirs));
        assert!(s.find_in_graveyard(P0, &TRIAL_OF_A_TIME_LORD).is_some());
        for card in &accused {
            assert!(s.find_on_battlefield(P1, card).is_some());
        }
    }
}
