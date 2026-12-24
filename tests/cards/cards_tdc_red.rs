//! Behaviour tests for the red Tarkir: Dragonstorm Commander (TDC) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

/// The permanents `player` controls with this name ("Goblin Token").
fn named(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

fn to_step(s: &GameState, step: Step) -> GameState {
    advance_until(s, |s| s.turn.step == step && s.priority.is_some())
}

/// Answers a "target opponent" the engine asks about.
fn at_opponent(s: &GameState) -> GameState {
    match s.pending {
        Some(Decision::TriggerTargets { .. }) => choose_targets(s, P0, vec![Target::Player(P1)]),
        _ => s.clone(),
    }
}

// ----- Caldera Pyremaw --------------------------------------------------------

/// Caldera Pyremaw grows, then burns for its new power; gone by then, for
/// the power it had.
#[test]
fn caldera_pyremaw_burns_for_its_power() {
    let s = plenty(plenty(Scenario::new(), P0), P1)
        .battlefield(P0, &[CALDERA_PYREMAW])
        .hand(P0, &[DIVINATION])
        .hand(P1, &[MURDER])
        .unknown_library(P0, 3)
        .build();
    let dragon = bf(&s, P0, &CALDERA_PYREMAW);
    let s = at_opponent(&cast(&s, P0, &DIVINATION, vec![], Payment::from_pool()));
    let grown = resolve_top(&s);
    assert_eq!(pt(&grown, dragon), (4, 4));
    assert_eq!(grown.player(P1).life, 16);
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&play(&s, P1, &MURDER, vec![obj(dragon)]));
    assert_eq!(s.player(P1).life, 17);
}

// ----- Infantry Shield --------------------------------------------------------

/// Infantry Shield: menace, and Warriors for the creature's power as the
/// mobilize ability resolves, sacrificed at the next end step.
#[test]
fn infantry_shield_mobilizes_the_equipped_creatures_power() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS, FOREST])
        .attached(P0, &INFANTRY_SHIELD, P0, &GRIZZLY_BEARS)
        .hand(P0, &[GIANT_GROWTH])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let forest = bf(&s, P0, &FOREST);
    assert!(s.has_keyword(bears, Keyword::Menace));
    let s = attack(&s, P0, &[bears], P1);
    assert_eq!(s.stack.len(), 1);
    let two = resolve_top(&s);
    let warriors = named(&two, P0, "Warrior Token");
    assert_eq!(warriors.len(), 2);
    assert!(warriors.iter().all(|w| two.object(*w).unwrap().tapped));
    assert!(two.stack.is_empty(), "they didn't attack");
    let after = to_step(&two, Step::EndOfCombat);
    assert_eq!(after.player(P1).life, 16);
    let gone = through_end_step(&after);
    assert!(named(&gone, P0, "Warrior Token").is_empty());
    let grown = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![obj(bears)],
        Payment::tap(&[forest]),
    )));
    assert_eq!(named(&grown, P0, "Warrior Token").len(), 5);
}

// ----- Parapet Thrasher -------------------------------------------------------

/// Parapet Thrasher: once for the Dragons' damage dealt together, each mode
/// once a turn; "each other opponent" is nobody with two players.
#[test]
fn parapet_thrasher_chooses_a_new_mode_each_time() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[PARAPET_THRASHER, SHIVAN_DRAGON, SOL_RING])
        .battlefield(P1, &[SOL_RING, GRIZZLY_BEARS])
        .library(P0, &[FOREST, ISLAND])
        .build();
    let thrasher = bf(&s, P0, &PARAPET_THRASHER);
    let dragon = bf(&s, P0, &SHIVAN_DRAGON);
    let ring = bf(&s, P1, &SOL_RING);
    let s = advance_until(&attack(&s, P0, &[thrasher, dragon], P1), |s| {
        matches!(s.pending, Some(Decision::TriggerMode { .. }))
    });
    assert_eq!(s.player(P1).life, 11);
    let destroyed = option(&s, P0, 0);
    let destroyed = if destroyed.pending.is_some() {
        assert!(
            apply(
                &destroyed,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![obj(bf(&s, P0, &SOL_RING))],
                },
                &ApplyFlags::NONE,
            )
            .is_err(),
            "that opponent's"
        );
        choose_targets(&destroyed, P0, vec![obj(ring)])
    } else {
        destroyed
    };
    assert_eq!(destroyed.stack.len(), 1, "one trigger for both Dragons");
    assert!(resolve_top(&destroyed).object(ring).is_none());
    let nobody = resolve_top(&option(&s, P0, 1));
    assert_eq!(nobody.player(P1).life, 11);
    assert_eq!(nobody.player(P0).life, 20);
    let s = resolve_top(&option(&s, P0, 2));
    let forest = exiled(&s, &FOREST);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    let s = act(&s, GameAction::play_land(P0, forest).build());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
}

/// With two combat damage steps, the mode chosen first is no longer there.
#[test]
fn parapet_thrasher_cant_repeat_a_mode_in_a_turn() {
    let double = CardDefinition::creature(
        OracleId::new("test-tdc-red-dragon"),
        "Test Dragon",
        "{0}",
        &["Dragon"],
        1,
        1,
    )
    .with_keywords(&[Keyword::DoubleStrike]);
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[PARAPET_THRASHER])
        .permanent(P0, double)
        .library(P0, &[FOREST, ISLAND])
        .battlefield(P1, &[SOL_RING])
        .build();
    let dragon = s.find_on_battlefield_named(P0, "Test Dragon").unwrap();
    let mode = |s: &GameState| matches!(s.pending, Some(Decision::TriggerMode { .. }));
    let s = advance_until(&attack(&s, P0, &[dragon], P1), mode);
    let s = resolve_top(&option(&s, P0, 2));
    let s = advance_until(&s, mode);
    match &s.pending {
        Some(Decision::TriggerMode { available, .. }) => assert_eq!(available, &vec![0, 1]),
        other => panic!("{other:?}"),
    }
}

// ----- Redoubled Stormsinger --------------------------------------------------

/// Redoubled Stormsinger copies the creature tokens that entered this turn,
/// tapped and attacking, and sacrifices the copies; not older tokens, nor
/// nontoken creatures.
#[test]
fn redoubled_stormsinger_copies_this_turns_tokens() {
    let old = CardDefinition {
        is_token: true,
        ..CardDefinition::creature(
            OracleId::new("test-tdc-red-old"),
            "Old Token",
            "",
            &["Goblin"],
            1,
            1,
        )
    };
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[REDOUBLED_STORMSINGER])
        .permanent(P0, old)
        .hand(P0, &[KRENKOS_COMMAND, MEMNITE])
        .build();
    let singer = bf(&s, P0, &REDOUBLED_STORMSINGER);
    let s = cast_mode(&s, P0, &KRENKOS_COMMAND, vec![], Payment::from_pool(), None);
    let s = play(&resolve_top(&s), P0, &MEMNITE, vec![]);
    assert_eq!(named(&s, P0, "Goblin Token").len(), 2);
    let s = resolve_top(&attack(&to_declare_attackers(&s), P0, &[singer], P1));
    assert_eq!(named(&s, P0, "Goblin Token").len(), 4);
    assert_eq!(named(&s, P0, "Old Token").len(), 1);
    assert_eq!(s.find_all_on_battlefield(P0, &MEMNITE).len(), 1);
    let s = to_step(&s, Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 15, "3 + 1 + 1");
    let s = through_end_step(&s);
    assert_eq!(named(&s, P0, "Goblin Token").len(), 2);
}

// ----- Thundermane Dragon -----------------------------------------------------

/// Thundermane Dragon: a creature spell with power 4 or greater from the top
/// of the library, with haste until end of turn.
#[test]
fn thundermane_dragon_casts_big_creatures_with_haste() {
    let on_top = |card: &OracleId| {
        plenty(Scenario::new(), P0)
            .battlefield(P0, &[THUNDERMANE_DRAGON])
            .hand(P0, &[CRAW_WURM])
            .library(P0, &[card.clone(), FOREST])
            .unknown_library(P1, 3)
            .build()
    };
    let cast_top =
        |s: &GameState| cast_from(s, P0, s.player(P0).library[0], vec![], Payment::from_pool());
    assert!(on_top(&HILL_GIANT).may_look_at_top_of_library(P0));
    assert!(cast_top(&on_top(&HILL_GIANT)).is_err(), "power 3");
    assert!(cast_top(&on_top(&TIDINGS)).is_err());
    let s = resolve_top(&cast_top(&on_top(&SHIVAN_DRAGON)).unwrap());
    let shivan = bf(&s, P0, &SHIVAN_DRAGON);
    assert!(s.has_keyword(shivan, Keyword::Haste));
    let from_hand = play(&s, P0, &CRAW_WURM, vec![]);
    assert!(!from_hand.has_keyword(bf(&from_hand, P0, &CRAW_WURM), Keyword::Haste));
    let hit = attack(&to_declare_attackers(&s), P0, &[shivan], P1);
    assert!(hit.object(shivan).unwrap().tapped);
    let s = advance_until(&s, |s| s.turn.active_player == P1 && s.priority.is_some());
    assert!(!s.has_keyword(shivan, Keyword::Haste));
}

/// The haste stays if Thundermane Dragon leaves.
#[test]
fn thundermane_dragons_haste_outlasts_it() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[THUNDERMANE_DRAGON])
        .hand(P0, &[MURDER])
        .library(P0, &[SHIVAN_DRAGON, FOREST])
        .build();
    let dragon = bf(&s, P0, &THUNDERMANE_DRAGON);
    let top = s.player(P0).library[0];
    let s = resolve_top(&cast_from(&s, P0, top, vec![], Payment::from_pool()).unwrap());
    let s = play(&s, P0, &MURDER, vec![obj(dragon)]);
    assert!(s.object(dragon).is_none());
    assert!(s.has_keyword(bf(&s, P0, &SHIVAN_DRAGON), Keyword::Haste));
}

// ----- Will of the Jeskai -----------------------------------------------------

/// Will of the Jeskai: each player may discard their hand (even an empty
/// one) and draw five.
#[test]
fn will_of_the_jeskai_offers_each_player_a_new_hand() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[WILL_OF_THE_JESKAI])
        .hand(P1, &[FOREST, FOREST])
        .unknown_library(P0, 6)
        .unknown_library(P1, 6)
        .build();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &WILL_OF_THE_JESKAI,
        vec![],
        Payment::from_pool(),
        Some(0),
    ));
    let s = option(&s, P0, 1);
    assert!(
        s.player(P0).hand.is_empty(),
        "both decide first (101.4, 608.2e)"
    );
    let kept = option(&s, P1, 0);
    assert_eq!(kept.player(P0).hand.len(), 5);
    assert_eq!(kept.player(P1).hand.len(), 2);
    let fresh = option(&s, P1, 1);
    assert_eq!(fresh.player(P1).hand.len(), 5);
    assert_eq!(fresh.player(P1).graveyard.len(), 2);
}

/// Its second mode: flashback for the mana cost, this turn, on your instants
/// and sorceries; both modes only with a commander.
#[test]
fn will_of_the_jeskai_gives_flashback() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[WILL_OF_THE_JESKAI])
        .graveyard(P0, &[SHOCK])
        .build();
    let card = s.find_in_hand(P0, &WILL_OF_THE_JESKAI).unwrap();
    assert!(
        apply(
            &s,
            GameAction::cast(P0, card)
                .modes(vec![0, 1])
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
        .is_err(),
        "no commander"
    );
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    let flashback = Payment {
        alternative: Some(AlternativeCost::Flashback),
        ..Payment::from_pool()
    };
    let target = vec![Target::Player(P1)];
    assert!(cast_from(&s, P0, shock, target.clone(), flashback.clone()).is_err());
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &WILL_OF_THE_JESKAI,
        vec![],
        Payment::from_pool(),
        Some(1),
    ));
    let s = resolve_top(&cast_from(&s, P0, shock, target, flashback).unwrap());
    assert_eq!(s.player(P1).life, 18);
    exiled(&s, &SHOCK);
}

// ----- Zenith Festival --------------------------------------------------------

/// Zenith Festival: the top X cards may be played until the end of your next
/// turn.
#[test]
fn zenith_festival_exiles_x_cards_to_play() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[ZENITH_FESTIVAL])
        .library(P0, &[FOREST, ISLAND, MOUNTAIN, FOREST, FOREST])
        .unknown_library(P1, 3)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &ZENITH_FESTIVAL,
        vec![],
        2,
        Payment::from_pool(),
    ));
    assert_eq!(exiled_owned_by(&s, P0).len(), 2);
    let forest = exiled(&s, &FOREST);
    let island = exiled(&s, &ISLAND);
    let s = act(&s, GameAction::play_land(P0, forest).build());
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain && s.priority.is_some()
    });
    let s = act(&s, GameAction::play_land(P0, island).build());
    assert!(s.find_on_battlefield(P0, &ISLAND).is_some());
}

/// Harmonize {X}{R}{R}: from the graveyard, reduced by a tapped creature's
/// power, then exiled.
#[test]
fn zenith_festival_harmonizes() {
    let s = Scenario::new()
        .graveyard(P0, &[ZENITH_FESTIVAL])
        .battlefield(P0, &[HILL_GIANT])
        .library(P0, &[FOREST, ISLAND, MOUNTAIN, FOREST])
        .mana(P0, ManaType::Red, 2)
        .build();
    let card = s.find_in_graveyard(P0, &ZENITH_FESTIVAL).unwrap();
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = act(
        &s,
        GameAction::cast(P0, card)
            .x(3)
            .payment(Payment {
                alternative: Some(AlternativeCost::Harmonize),
                additional: vec![AdditionalCost::Harmonize(giant)],
                ..Payment::from_pool()
            })
            .build(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).library.len(), 1);
    exiled(&s, &ZENITH_FESTIVAL);
}

// ----- Transforming Flourish --------------------------------------------------

/// Casts it at P1's Hill Giant and declines the copy, with this library.
fn flourish_at_giant(extra: Scenario) -> GameState {
    let s = plenty(extra, P0)
        .hand(P0, &[TRANSFORMING_FLOURISH])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = cast(
        &s,
        P0,
        &TRANSFORMING_FLOURISH,
        vec![obj(giant)],
        Payment::from_pool(),
    );
    let s = option(&resolve_top(&s), P0, 0);
    assert_eq!(s.stack.len(), 1, "declined: nobody copies it");
    s
}

/// Transforming Flourish: its controller exiles down to a nonland card and
/// may cast it for free; declined, it stays in exile.
#[test]
fn transforming_flourish_offers_a_nonland_card() {
    let library = Scenario::new().library(P1, &[FOREST, ISLAND, SERRA_ANGEL, SHOCK]);
    let s = resolve_top(&flourish_at_giant(library));
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert_eq!(exiled_owned_by(&s, P1).len(), 3);
    let angel = exiled(&s, &SERRA_ANGEL);
    let kept = option(&s, P1, 0);
    assert!(kept.stack.is_empty() && kept.pending.is_none());
    assert_eq!(exiled_owned_by(&kept, P1).len(), 3);
    let forest = exiled(&s, &FOREST);
    assert!(cast_from(&s, P1, forest, vec![], free()).is_err());
    let s = resolve_top(&cast_from(&s, P1, angel, vec![], free()).unwrap());
    bf(&s, P1, &SERRA_ANGEL);
}

/// Transforming Flourish: nothing is exiled for a permanent that isn't
/// destroyed, and with no nonland card there's nothing to cast.
#[test]
fn transforming_flourish_only_if_destroyed() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[TRANSFORMING_FLOURISH])
        .battlefield(P1, &[DARKSTEEL_MYR])
        .library(P1, &[SERRA_ANGEL])
        .build();
    let myr = bf(&s, P1, &DARKSTEEL_MYR);
    let s = cast(
        &s,
        P0,
        &TRANSFORMING_FLOURISH,
        vec![obj(myr)],
        Payment::from_pool(),
    );
    let s = resolve_top(&option(&resolve_top(&s), P0, 0));
    assert!(s.pending.is_none());
    assert_eq!(s.player(P1).library.len(), 1);

    let s = flourish_at_giant(Scenario::new().library(P1, &[FOREST, ISLAND]));
    let s = resolve_top(&s);
    assert!(s.pending.is_none());
    assert_eq!(exiled_owned_by(&s, P1).len(), 2);
}

/// Transforming Flourish copied: the opponent's copy, aimed at what they
/// don't control, resolves first, then yours, then the spell.
#[test]
fn transforming_flourish_demonstrates() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[TRANSFORMING_FLOURISH])
        .battlefield(P0, &[SERRA_ANGEL])
        .battlefield(P1, &[HILL_GIANT, ORNITHOPTER])
        .library(P0, &[GRIZZLY_BEARS, FOREST])
        .library(P1, &[FOREST, ISLAND])
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let thopter = bf(&s, P1, &ORNITHOPTER);
    let angel = bf(&s, P0, &SERRA_ANGEL);
    let card = s.find_in_hand(P0, &TRANSFORMING_FLOURISH).unwrap();
    assert!(
        cast_from(&s, P0, card, vec![obj(angel)], Payment::from_pool()).is_err(),
        "one you don't control"
    );
    let s = cast(
        &s,
        P0,
        &TRANSFORMING_FLOURISH,
        vec![obj(giant)],
        Payment::from_pool(),
    );
    let s = option(&resolve_top(&s), P0, 1);
    let s = choose_targets(&s, P0, vec![obj(thopter)]);
    let s = choose_targets(&s, P1, vec![obj(angel)]);
    assert_eq!(s.stack.len(), 3);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &SERRA_ANGEL).is_some());
    let bears = exiled(&s, &GRIZZLY_BEARS);
    let s = cast_from(&s, P0, bears, vec![], free()).unwrap();
    let s = resolve_top(&resolve_top(&s));
    bf(&s, P0, &GRIZZLY_BEARS);
    assert!(s.find_in_graveyard(P1, &ORNITHOPTER).is_some());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
}
