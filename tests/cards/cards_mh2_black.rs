//! Behaviour tests for the black Modern Horizons 2 (MH2) cards, each checked
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn in_graveyard(s: &GameState, p: PlayerId, card: &OracleId) -> bool {
    s.find_in_graveyard(p, card).is_some()
}

fn on_battlefield(s: &GameState, p: PlayerId, card: &OracleId) -> bool {
    s.find_on_battlefield(p, card).is_some()
}

fn lives(s: &GameState) -> (i32, i32) {
    (s.player(P0).life, s.player(P1).life)
}

/// How many tokens of that name `p` controls.
fn tokens(s: &GameState, p: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .count()
}

/// Answers a trigger's target choice, if it's asked (one legal target may
/// be taken at once).
fn aim(s: &GameState, target: Target) -> GameState {
    if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(s, P0, vec![target])
    } else {
        s.clone()
    }
}

/// `choose`, when it's asked.
fn choose_if_asked(s: &GameState, p: PlayerId, objects: Vec<ObjectId>) -> GameState {
    if s.pending.is_some() {
        choose(s, p, objects)
    } else {
        s.clone()
    }
}

fn try_choose(
    s: &GameState,
    p: PlayerId,
    objects: Vec<ObjectId>,
) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::ChooseObjects { player: p, objects },
        &ApplyFlags::NONE,
    )
}

fn discarding(card: ObjectId) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Discard(card)],
        ..Payment::from_pool()
    }
}

fn exiling(cards: &[ObjectId]) -> Payment {
    Payment {
        additional: cards.iter().map(|c| AdditionalCost::Exile(*c)).collect(),
        ..Payment::from_pool()
    }
}

fn with_alternative(alternative: AlternativeCost, payment: Payment) -> Payment {
    Payment {
        alternative: Some(alternative),
        ..payment
    }
}

/// Activates the ability `fragment` names of P0's `card`, paying `payment`.
fn activated(
    s: &GameState,
    card: &OracleId,
    fragment: &str,
    payment: Payment,
) -> Result<GameState, InvalidAction> {
    let id = bf(s, P0, card);
    activate(s, P0, id, ability_index(s, id, fragment), vec![], payment)
}

/// The card a pending madness offer is about.
fn madness_offer(s: &GameState) -> ObjectId {
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastIfAble { card, .. },
            ..
        }) => *card,
        other => panic!("no madness offer: {other:?}"),
    }
}

// ----- Archfiend of Sorrows

#[test]
fn archfiend_of_sorrows_shrinks_opposing_creatures() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[ARCHFIEND_OF_SORROWS])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let s = resolve_stack(&play(&s, P0, &ARCHFIEND_OF_SORROWS, vec![]));
    assert!(in_graveyard(&s, P1, &GRIZZLY_BEARS), "a 2/2 dies");
    assert_eq!(pt(&s, bf(&s, P1, &HILL_GIANT)), (1, 1));
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (2, 2), "yours don't");
    assert_eq!(pt(&s, bf(&s, P0, &ARCHFIEND_OF_SORROWS)), (4, 5));
}

/// Unearthed, it has haste, triggers again, and is exiled if it would die.
#[test]
fn archfiend_of_sorrows_unearthed() {
    let s = plenty(Scenario::new(), P0)
        .graveyard(P0, &[ARCHFIEND_OF_SORROWS])
        .hand(P0, &[MURDER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P1, 3)
        .build();
    let s = activate_from_graveyard(
        &s,
        P0,
        &ARCHFIEND_OF_SORROWS,
        "Unearth",
        Payment::from_pool(),
    );
    let s = resolve_stack(&s);
    let fiend = bf(&s, P0, &ARCHFIEND_OF_SORROWS);
    assert!(s.has_keyword(fiend, Keyword::Haste));
    assert!(in_graveyard(&s, P1, &GRIZZLY_BEARS));
    let murdered = play(&s, P0, &MURDER, vec![Target::Object(fiend)]);
    exiled(&murdered, &ARCHFIEND_OF_SORROWS);
    let s = through_end_step(&s);
    exiled(&s, &ARCHFIEND_OF_SORROWS);
}

// ----- Archon of Cruelty

#[test]
fn archon_of_cruelty_enters() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[ARCHON_OF_CRUELTY])
        .unknown_library(P0, 2)
        .battlefield(P1, &[GRIZZLY_BEARS, JACE_BELEREN, FOREST])
        .hand(P1, &[SWAMP, PLAINS])
        .build();
    let s = aim(
        &play(&s, P0, &ARCHON_OF_CRUELTY, vec![]),
        Target::Player(P1),
    );
    let s = resolve_top(&s);
    // The opponent chooses, among creatures and planeswalkers.
    let forest = bf(&s, P1, &FOREST);
    assert!(try_choose(&s, P1, vec![forest]).is_err());
    let s = choose(&s, P1, vec![bf(&s, P1, &JACE_BELEREN)]);
    assert!(in_graveyard(&s, P1, &JACE_BELEREN), "sacrificed first");
    let s = choose(&s, P1, vec![s.find_in_hand(P1, &SWAMP).unwrap()]);
    assert!(in_graveyard(&s, P1, &SWAMP));
    assert!(on_battlefield(&s, P1, &GRIZZLY_BEARS));
    assert_eq!(lives(&s), (23, 17));
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Attacking triggers it too; with nothing to sacrifice or discard, the rest
/// still happens.
#[test]
fn archon_of_cruelty_attacks() {
    let s = Scenario::new()
        .battlefield(P0, &[ARCHON_OF_CRUELTY])
        .unknown_library(P0, 2)
        .step(Step::DeclareAttackers)
        .build();
    let s = attack(&s, P0, &[bf(&s, P0, &ARCHON_OF_CRUELTY)], P1);
    let s = resolve_stack(&aim(&s, Target::Player(P1)));
    assert_eq!(lives(&s), (23, 17));
    assert_eq!(s.player(P0).hand.len(), 1);
}

// ----- Bone Shards

#[test]
fn bone_shards_sacrifices_or_discards() {
    let s = Scenario::new()
        .hand(P0, &[BONE_SHARDS, FOREST])
        .battlefield(P0, &[GRIZZLY_BEARS, SWAMP])
        .battlefield(P1, &[HILL_GIANT, JACE_BELEREN])
        .mana(P0, ManaType::Black, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let giant = vec![Target::Object(bf(&s, P1, &HILL_GIANT))];
    let jace = vec![Target::Object(bf(&s, P1, &JACE_BELEREN))];
    let cast =
        |targets: &Vec<Target>, payment| try_cast(&s, P0, &BONE_SHARDS, targets.clone(), payment);
    assert!(cast(&giant, Payment::from_pool()).is_err(), "neither");
    let both = Payment {
        additional: vec![
            AdditionalCost::Sacrifice(bears),
            AdditionalCost::Discard(forest),
        ],
        ..Payment::from_pool()
    };
    assert!(cast(&giant, both).is_err(), "exactly one");
    assert!(
        cast(&giant, sacrificing(bf(&s, P0, &SWAMP))).is_err(),
        "a creature"
    );
    let sacrificed = resolve_top(&cast(&giant, sacrificing(bears)).unwrap());
    assert!(in_graveyard(&sacrificed, P1, &HILL_GIANT));
    assert!(in_graveyard(&sacrificed, P0, &GRIZZLY_BEARS));
    assert!(sacrificed.find_in_hand(P0, &FOREST).is_some());
    let discarded = resolve_top(&cast(&jace, discarding(forest)).unwrap());
    assert!(in_graveyard(&discarded, P1, &JACE_BELEREN));
    assert!(in_graveyard(&discarded, P0, &FOREST));
    assert!(on_battlefield(&discarded, P0, &GRIZZLY_BEARS));
}

// ----- Cabal Initiate

#[test]
fn cabal_initiate_gains_lifelink_and_reaches_threshold() {
    let s = Scenario::new()
        .battlefield(P0, &[CABAL_INITIATE])
        .graveyard(P0, &[SWAMP; 6])
        .graveyard(P1, &[SWAMP; 9])
        .hand(P0, &[FOREST])
        .build();
    let initiate = bf(&s, P0, &CABAL_INITIATE);
    assert_eq!(pt(&s, initiate), (2, 1), "six cards");
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = activated(&s, &CABAL_INITIATE, "Discard a card", discarding(forest)).unwrap();
    assert_eq!(pt(&s, initiate), (3, 3), "seven once discarded");
    assert!(!s.has_keyword(initiate, Keyword::Lifelink));
    let s = resolve_top(&s);
    assert!(s.has_keyword(initiate, Keyword::Lifelink));
}

// ----- Clattering Augur

#[test]
fn clattering_augur_draws_and_comes_back() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[CLATTERING_AUGUR])
        .graveyard(P0, &[CLATTERING_AUGUR])
        .unknown_library(P0, 2)
        .build();
    let s = resolve_stack(&play(&s, P0, &CLATTERING_AUGUR, vec![]));
    assert_eq!(lives(&s), (19, 20));
    assert_eq!(s.player(P0).hand.len(), 1);
    let s = activate_from_graveyard(
        &s,
        P0,
        &CLATTERING_AUGUR,
        "Return this card",
        Payment::from_pool(),
    );
    assert!(s.find_in_hand(P0, &CLATTERING_AUGUR).is_some());
    assert!(!in_graveyard(&s, P0, &CLATTERING_AUGUR));
}

#[test]
fn clattering_augur_cant_block() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[CLATTERING_AUGUR, HILL_GIANT])
        .step(Step::DeclareAttackers)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = to_declare_blockers(&attack(&s, P0, &[bears], P1));
    let blocks = |card: &OracleId| try_declare_blocks(&s, P1, &[(bf(&s, P1, card), bears)]);
    assert!(blocks(&CLATTERING_AUGUR).is_err());
    assert!(blocks(&HILL_GIANT).is_ok());
}

// ----- Damn

/// {B}{B}: one target, regeneration shield or not.
#[test]
fn damn_destroys_a_creature_that_cant_regenerate() {
    let s = Scenario::new()
        .hand(P0, &[DAMN])
        .battlefield(P0, &[DRUDGE_SKELETONS, GRIZZLY_BEARS])
        .battlefield(P1, &[TROLL_ASCETIC])
        .mana(P0, ManaType::Black, 3)
        .build();
    let troll = bf(&s, P1, &TROLL_ASCETIC);
    let skeletons = bf(&s, P0, &DRUDGE_SKELETONS);
    let s = resolve_top(&use_ability(&s, P0, &DRUDGE_SKELETONS, "Regenerate", vec![]).unwrap());
    let paid = Payment::from_pool;
    assert!(
        try_cast(&s, P0, &DAMN, vec![Target::Object(troll)], paid()).is_err(),
        "hexproof"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &DAMN,
        vec![Target::Object(skeletons)],
        paid(),
    ));
    assert!(in_graveyard(&s, P0, &DRUDGE_SKELETONS));
    assert!(on_battlefield(&s, P0, &GRIZZLY_BEARS));
}

/// Overloaded for {2}{W}{W}, it has no targets and destroys each creature,
/// hexproof ones and those with protection from black too.
#[test]
fn damn_overloaded_destroys_each_creature() {
    let s = Scenario::new()
        .hand(P0, &[DAMN])
        .battlefield(P0, &[DRUDGE_SKELETONS, FOREST])
        .battlefield(P1, &[TROLL_ASCETIC, WHITE_KNIGHT, JACE_BELEREN])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_top(&use_ability(&s, P0, &DRUDGE_SKELETONS, "Regenerate", vec![]).unwrap());
    let overload = || with_alternative(AlternativeCost::Overload, Payment::from_pool());
    let troll = bf(&s, P1, &TROLL_ASCETIC);
    assert!(try_cast(&s, P0, &DAMN, vec![Target::Object(troll)], overload()).is_err());
    let s = cast(&s, P0, &DAMN, vec![], overload());
    assert!(s.player(P0).mana_pool.is_empty(), "{{2}}{{W}}{{W}}");
    assert_eq!(s.object(spell_at(&s, 0)).unwrap().card.name, "Damn");
    let s = resolve_top(&s);
    assert!(in_graveyard(&s, P0, &DRUDGE_SKELETONS));
    assert!(in_graveyard(&s, P1, &TROLL_ASCETIC));
    assert!(in_graveyard(&s, P1, &WHITE_KNIGHT));
    assert!(on_battlefield(&s, P1, &JACE_BELEREN));
    assert!(on_battlefield(&s, P0, &FOREST));
}

// ----- Dauthi Voidwalker

fn void_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .unwrap()
        .counter(&CounterKind::Named("void".into()))
}

/// The opponent's cards are exiled with void counters from anywhere (dying,
/// discarded, a resolving spell); your own cards and their tokens aren't.
#[test]
fn dauthi_voidwalker_exiles_the_opponents_cards() {
    let s = plenty(plenty(Scenario::new(), P0), P1)
        .battlefield(P0, &[DAUTHI_VOIDWALKER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[MURDER, HYMN_TO_TOURACH, MURDER])
        .hand(P1, &[RAISE_THE_ALARM, FOREST, SWAMP])
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = play(&s, P0, &MURDER, vec![Target::Object(bears)]);
    assert_eq!(void_counters(&s, exiled(&s, &GRIZZLY_BEARS)), 1);
    assert!(in_graveyard(&s, P0, &MURDER), "your own card");
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&cast(
        &s,
        P1,
        &RAISE_THE_ALARM,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(void_counters(&s, exiled(&s, &RAISE_THE_ALARM)), 1);
    let soldier = s.permanents().find(|o| o.card.is_token).unwrap().id;
    let s = play(&s, P0, &MURDER, vec![Target::Object(soldier)]);
    assert!(s.object(soldier).is_none(), "the token died");
    assert_eq!(s.exile.len(), 2, "tokens aren't cards");
    let s = play(&s, P0, &HYMN_TO_TOURACH, vec![Target::Player(P1)]);
    assert!(s.player(P1).graveyard.is_empty());
    assert_eq!(s.exile.len(), 4);
    assert!(s.exile.iter().all(|id| void_counters(&s, *id) == 1));
}

/// The board for its last ability: void-countered Grizzly Bears and Forest,
/// and a Hill Giant exiled without a counter.
fn voidwalker_board() -> GameState {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[DAUTHI_VOIDWALKER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[MURDER, TOURACHS_CANTICLE])
        .hand(P1, &[FOREST])
        .exile(P1, &[HILL_GIANT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = play(&s, P0, &MURDER, vec![Target::Object(bears)]);
    let s = play(&s, P0, &TOURACHS_CANTICLE, vec![Target::Player(P1)]);
    let forest = s.find_in_hand(P1, &FOREST);
    choose_if_asked(&s, P0, forest.into_iter().collect())
}

fn use_voidwalker(s: &GameState) -> GameState {
    let s = activated(
        s,
        &DAUTHI_VOIDWALKER,
        "Choose an exiled",
        Payment::from_pool(),
    )
    .unwrap();
    assert!(in_graveyard(&s, P0, &DAUTHI_VOIDWALKER), "sacrificed");
    assert!(s.pending.is_none(), "it doesn't target");
    resolve_top(&s)
}

#[test]
fn dauthi_voidwalker_casts_the_chosen_card_free() {
    let s = use_voidwalker(&voidwalker_board());
    let bears = exiled(&s, &GRIZZLY_BEARS);
    let giant = exiled(&s, &HILL_GIANT);
    let forest = exiled(&s, &FOREST);
    assert!(try_choose(&s, P0, vec![giant]).is_err(), "no void counter");
    assert!(try_choose(&s, P0, vec![]).is_err(), "one is chosen");
    let s = choose(&s, P0, vec![bears]);
    assert!(
        apply(
            &s,
            GameAction::play_land(P0, forest).build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "only the chosen card"
    );
    // Rule 118.9: nothing is paid.
    let played = cast_from(&s, P0, bears, vec![], free()).unwrap();
    let mana = |s: &GameState| s.player(P0).mana_pool.clone();
    assert_eq!(mana(&played), mana(&s));
    let played = resolve_top(&played);
    assert!(on_battlefield(&played, P0, &GRIZZLY_BEARS));
    // Normal timing: not in the end step; and only this turn.
    let end = advance_until(&s, |s| s.turn.step == Step::End);
    assert!(cast_from(&end, P0, bears, vec![], free()).is_err());
    let next = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain
    });
    assert!(cast_from(&next, P0, bears, vec![], free()).is_err());
}

#[test]
fn dauthi_voidwalker_plays_a_land() {
    let s = use_voidwalker(&voidwalker_board());
    let forest = exiled(&s, &FOREST);
    let s = choose(&s, P0, vec![forest]);
    let s = act(&s, GameAction::play_land(P0, forest).build());
    assert!(on_battlefield(&s, P0, &FOREST));
}

// ----- Discerning Taste

/// Casts Discerning Taste with this library and takes `card`.
fn taste(library: &[OracleId], card: &OracleId) -> GameState {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[DISCERNING_TASTE])
        .library(P0, library)
        .build();
    let s = play(&s, P0, &DISCERNING_TASTE, vec![]);
    let card = find_in_library(&s, P0, card);
    choose_if_asked(&s, P0, card.into_iter().collect())
}

#[test]
fn discerning_taste_gains_the_greatest_power_put_into_the_graveyard() {
    let library = [
        SERRA_ANGEL,
        HILL_GIANT,
        FOREST,
        GRIZZLY_BEARS,
        ARCHON_OF_CRUELTY,
    ];
    let s = taste(&library, &FOREST);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(s.player(P0).life, 24, "the Angel, not the fifth card");
    assert_eq!(s.player(P0).library.len(), 1);
    assert_eq!(s.player(P0).graveyard.len(), 4, "three and the spell");
    let s = taste(&library, &SERRA_ANGEL);
    assert_eq!(s.player(P0).life, 23, "the Giant, not the card in hand");
}

#[test]
fn discerning_taste_with_no_creature_or_a_small_library() {
    let s = taste(&[GRIZZLY_BEARS, FOREST, SWAMP, PLAINS], &GRIZZLY_BEARS);
    assert_eq!(s.player(P0).life, 20);
    let s = taste(&[GRIZZLY_BEARS, FOREST], &FOREST);
    assert_eq!(s.player(P0).life, 22);
    assert!(s.player(P0).library.is_empty());
    let s = taste(&[GRIZZLY_BEARS], &GRIZZLY_BEARS);
    assert_eq!(s.player(P0).life, 20);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
}

/// Cards exiled instead weren't put into the graveyard this way.
#[test]
fn discerning_taste_counts_only_what_reached_the_graveyard() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P1, &[DAUTHI_VOIDWALKER])
        .hand(P0, &[DISCERNING_TASTE])
        .library(P0, &[SERRA_ANGEL, FOREST, SWAMP, PLAINS])
        .build();
    let s = play(&s, P0, &DISCERNING_TASTE, vec![]);
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    exiled(&s, &SERRA_ANGEL);
    assert_eq!(s.player(P0).life, 20);
}

// ----- Echoing Return

#[test]
fn echoing_return_returns_every_card_with_that_name() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[ECHOING_RETURN])
        .graveyard(P0, &[GRIZZLY_BEARS, SERRA_ANGEL, GRIZZLY_BEARS, FOREST])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .build();
    let target =
        |p: PlayerId, card: &OracleId| vec![Target::Object(s.find_in_graveyard(p, card).unwrap())];
    let try_it = |t| try_cast(&s, P0, &ECHOING_RETURN, t, Payment::from_pool());
    assert!(try_it(target(P0, &FOREST)).is_err(), "a creature card");
    assert!(try_it(target(P1, &GRIZZLY_BEARS)).is_err(), "yours");
    let s = resolve_top(&try_it(target(P0, &GRIZZLY_BEARS)).unwrap());
    assert_eq!(s.player(P0).hand.len(), 2);
    assert!(!in_graveyard(&s, P0, &GRIZZLY_BEARS));
    assert!(in_graveyard(&s, P0, &SERRA_ANGEL));
    assert!(in_graveyard(&s, P1, &GRIZZLY_BEARS));
}

/// With its target gone it does nothing, even with others of that name.
#[test]
fn echoing_return_does_nothing_without_its_target() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[ECHOING_RETURN])
        .graveyard(P0, &[CLATTERING_AUGUR, CLATTERING_AUGUR])
        .build();
    let augur = s.find_in_graveyard(P0, &CLATTERING_AUGUR).unwrap();
    let paid = Payment::from_pool;
    let s = cast(&s, P0, &ECHOING_RETURN, vec![Target::Object(augur)], paid());
    let i = ability_index(&s, augur, "Return this card");
    let s = resolve_stack(&activate(&s, P0, augur, i, vec![], paid()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 1, "the one that returned itself");
    assert!(in_graveyard(&s, P0, &CLATTERING_AUGUR));
}

// ----- Feast of Sanity

#[test]
fn feast_of_sanity_triggers_for_each_discard() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[FEAST_OF_SANITY, CABAL_INITIATE])
        .battlefield(P1, &[RAGING_GOBLIN])
        .hand(P0, &[FOREST, HYMN_TO_TOURACH])
        .hand(P1, &[FOREST, FOREST])
        .build();
    let goblin = bf(&s, P1, &RAGING_GOBLIN);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = activated(&s, &CABAL_INITIATE, "Discard a card", discarding(forest)).unwrap();
    let s = resolve_stack(&choose_targets(&s, P0, vec![Target::Object(goblin)]));
    assert!(in_graveyard(&s, P1, &RAGING_GOBLIN));
    assert_eq!(lives(&s), (21, 20));
    let s = play(&s, P0, &HYMN_TO_TOURACH, vec![Target::Player(P1)]);
    assert!(s.stack.is_empty() && s.pending.is_none(), "only yours");
}

// ----- Flay Essence

#[test]
fn flay_essence_counts_every_counter() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[FLAY_ESSENCE])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT, JACE_BELEREN])
        .counters(P1, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 2)
        .counters(P1, &GRIZZLY_BEARS, CounterKind::Named("flying".into()), 1)
        .build();
    let flay = |card: &OracleId| {
        let s = play(
            &s,
            P0,
            &FLAY_ESSENCE,
            vec![Target::Object(bf(&s, P1, card))],
        );
        exiled(&s, card);
        s.player(P0).life
    };
    assert_eq!(flay(&GRIZZLY_BEARS), 23);
    assert_eq!(flay(&HILL_GIANT), 20);
    assert_eq!(flay(&JACE_BELEREN), 23, "loyalty counters");
}

// ----- Gilt-Blade Prowler

#[test]
fn gilt_blade_prowler_needs_a_discard() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[GILT_BLADE_PROWLER, CABAL_INITIATE])
        .hand(P0, &[FOREST, HYMN_TO_TOURACH])
        .hand(P1, &[FOREST, FOREST])
        .unknown_library(P0, 2)
        .build();
    let prowl =
        |s: &GameState| activated(s, &GILT_BLADE_PROWLER, "Draw a card", Payment::from_pool());
    assert!(prowl(&s).is_err());
    let s = play(&s, P0, &HYMN_TO_TOURACH, vec![Target::Player(P1)]);
    assert!(prowl(&s).is_err(), "the opponent's discards don't count");
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = activated(&s, &CABAL_INITIATE, "Discard a card", discarding(forest)).unwrap();
    let s = prowl(&s).unwrap();
    assert_eq!(s.player(P0).life, 19);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(prowl(&s).is_err(), "tapped");
}

// ----- Grief

fn grief_board(hand: &[OracleId]) -> GameState {
    Scenario::new()
        .hand(P0, hand)
        .hand(P1, &[SERRA_ANGEL, FOREST, LIGHTNING_BOLT])
        .build()
}

fn evoke_grief(s: &GameState, exile: &[ObjectId]) -> Result<GameState, InvalidAction> {
    let payment = with_alternative(AlternativeCost::Evoke, exiling(exile));
    try_cast(s, P0, &GRIEF, vec![], payment)
}

/// Evoked by exiling a black card, both triggers go on the stack: the
/// discard happens and it's sacrificed.
#[test]
fn grief_evoked_by_exiling_a_black_card() {
    let s = grief_board(&[GRIEF, DARK_RITUAL, LIGHTNING_BOLT, SWAMP]);
    let hand = |card: &OracleId| s.find_in_hand(P0, card).unwrap();
    assert!(evoke_grief(&s, &[]).is_err());
    assert!(evoke_grief(&s, &[hand(&LIGHTNING_BOLT)]).is_err(), "red");
    assert!(evoke_grief(&s, &[hand(&SWAMP)]).is_err(), "colorless");
    assert!(evoke_grief(&s, &[hand(&GRIEF)]).is_err(), "not itself");
    let s = evoke_grief(&s, &[hand(&DARK_RITUAL)]).unwrap();
    exiled(&s, &DARK_RITUAL);
    let s = aim(&resolve_top(&s), Target::Player(P1));
    assert!(on_battlefield(&s, P0, &GRIEF), "still there");
    assert_eq!(s.stack.len(), 2);
    let mut s = resolve_stack(&s);
    assert!(try_choose(&s, P0, vec![s.find_in_hand(P1, &FOREST).unwrap()]).is_err());
    s = choose(&s, P0, vec![s.find_in_hand(P1, &SERRA_ANGEL).unwrap()]);
    let s = resolve_stack(&s);
    assert!(in_graveyard(&s, P1, &SERRA_ANGEL));
    assert_eq!(s.player(P1).hand.len(), 2);
    assert!(in_graveyard(&s, P0, &GRIEF));
}

/// Cast for its mana cost it stays; so it does put onto the battlefield.
#[test]
fn grief_cast_normally_stays() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[GRIEF])
        .hand(P1, &[FOREST])
        .build();
    let s = aim(&play(&s, P0, &GRIEF, vec![]), Target::Player(P1));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_stack(&s);
    assert!(s.pending.is_none(), "no nonland card to choose");
    assert_eq!(s.player(P1).hand.len(), 1);
    assert!(s.has_keyword(bf(&s, P0, &GRIEF), Keyword::Menace));
}

/// With no mana it can be cast by evoking it, while there's another black
/// card to exile.
#[test]
fn grief_can_be_cast_with_no_mana() {
    let castable = |hand: &[OracleId]| {
        let s = grief_board(hand);
        queries::can_cast(&s, s.find_in_hand(P0, &GRIEF).unwrap(), false, None)
    };
    assert!(castable(&[GRIEF, DARK_RITUAL]));
    assert!(!castable(&[GRIEF, SWAMP]), "not itself");
}

/// A client learns from the query that evoking it exiles a black card, and
/// which cards could be.
#[test]
fn grief_evoke_cost_is_offered() {
    let s = grief_board(&[GRIEF, DARK_RITUAL, SWAMP]);
    let grief = s.find_in_hand(P0, &GRIEF).unwrap();
    let info = queries::cast_info(&s, grief, false).unwrap();
    let [evoke] = &info.keyword_costs[..] else {
        panic!("{:?}", info.keyword_costs);
    };
    assert_eq!(evoke.alternative, AlternativeCost::Evoke);
    assert!(evoke.label.contains("xile a black card"), "{}", evoke.label);
    let ritual = s.find_in_hand(P0, &DARK_RITUAL).unwrap();
    assert_eq!(evoke.costs[0].candidates, [ritual]);
}

// ----- Hell Mongrel, Kitchen Imp

/// Discarding Kitchen Imp to Hell Mongrel: the madness trigger is above the
/// ability it paid for; cast for {B} or put into the graveyard.
#[test]
fn hell_mongrel_discards_a_madness_card() {
    let s = Scenario::new()
        .battlefield(P0, &[HELL_MONGREL])
        .hand(P0, &[KITCHEN_IMP])
        .mana(P0, ManaType::Black, 1)
        .build();
    let mongrel = bf(&s, P0, &HELL_MONGREL);
    let imp = s.find_in_hand(P0, &KITCHEN_IMP).unwrap();
    let s = activated(&s, &HELL_MONGREL, "Discard a card", discarding(imp)).unwrap();
    exiled(&s, &KITCHEN_IMP);
    let s = resolve_top(&s);
    assert_eq!(pt(&s, mongrel), (4, 3), "the ability hasn't resolved");
    let paid = with_alternative(AlternativeCost::Madness, Payment::from_pool());
    let cast = cast_from(&s, P0, madness_offer(&s), vec![], paid).unwrap();
    assert!(cast.player(P0).mana_pool.is_empty());
    let cast = resolve_stack(&cast);
    let imp = bf(&cast, P0, &KITCHEN_IMP);
    assert!(cast.has_keyword(imp, Keyword::Flying) && cast.has_keyword(imp, Keyword::Haste));
    assert_eq!(pt(&cast, mongrel), (5, 4));
    let declined = resolve_stack(&option(&s, P0, 0));
    assert!(in_graveyard(&declined, P0, &KITCHEN_IMP));
    assert_eq!(pt(&declined, mongrel), (5, 4));
}

#[test]
fn hell_mongrel_has_madness() {
    let s = Scenario::new()
        .permanent(P0, discarder())
        .hand(P0, &[HELL_MONGREL])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = discard_for_life(&s, s.find_in_hand(P0, &HELL_MONGREL).unwrap());
    let paid = with_alternative(AlternativeCost::Madness, Payment::from_pool());
    let s = resolve_stack(&cast_from(&s, P0, madness_offer(&s), vec![], paid).unwrap());
    assert!(on_battlefield(&s, P0, &HELL_MONGREL));
    assert!(s.player(P0).mana_pool.is_empty(), "{{2}}{{B}}");
}

// ----- Legion Vanguard

#[test]
fn legion_vanguard_sacrifices_another_creature_to_explore() {
    let board = |library: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, &[LEGION_VANGUARD, GRIZZLY_BEARS])
            .library(P0, library)
            .mana(P0, ManaType::Black, 1)
            .build()
    };
    let explore = |s: &GameState, sacrificed| {
        activated(s, &LEGION_VANGUARD, "explores", sacrificing(sacrificed))
    };
    let s = board(&[FOREST]);
    let vanguard = bf(&s, P0, &LEGION_VANGUARD);
    assert!(explore(&s, vanguard).is_err(), "another creature");
    let s = resolve_top(&explore(&s, bf(&s, P0, &GRIZZLY_BEARS)).unwrap());
    assert!(in_graveyard(&s, P0, &GRIZZLY_BEARS));
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(pt(&s, vanguard), (2, 2));
    let s = board(&[HILL_GIANT]);
    let s = resolve_top(&explore(&s, bf(&s, P0, &GRIZZLY_BEARS)).unwrap());
    assert_eq!(pt(&s, bf(&s, P0, &LEGION_VANGUARD)), (3, 3));
    assert!(s.pending.is_some(), "back or into the graveyard");
}

// ----- Loathsome Curator

#[test]
fn loathsome_curator_exploits() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[LOATHSOME_CURATOR])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[TROLL_ASCETIC, BLACK_KNIGHT, SERRA_ANGEL])
        .build();
    let s = resolve_top(&play(&s, P0, &LOATHSOME_CURATOR, vec![]));
    let curator = bf(&s, P0, &LOATHSOME_CURATOR);
    assert!(s.has_keyword(curator, Keyword::Menace));
    let declined = choose(&s, P0, vec![]);
    assert!(declined.stack.is_empty() && declined.pending.is_none());
    // It may sacrifice itself, and still exploits a creature.
    let s = choose(&s, P0, vec![curator]);
    assert!(in_graveyard(&s, P0, &LOATHSOME_CURATOR));
    let aimed = |p: PlayerId, card: &OracleId| {
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bf(&s, p, card))],
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(aimed(P1, &SERRA_ANGEL).is_err(), "mana value 5");
    assert!(aimed(P0, &GRIZZLY_BEARS).is_err(), "you control it");
    let s = aim(&s, Target::Object(bf(&s, P1, &BLACK_KNIGHT)));
    let s = resolve_stack(&s);
    assert!(in_graveyard(&s, P1, &BLACK_KNIGHT));
}

// ----- Magus of the Bridge

#[test]
fn magus_of_the_bridge_watches_both_graveyards() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[MAGUS_OF_THE_BRIDGE, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[MURDER, MURDER, MURDER])
        .build();
    let murder = |s: &GameState, id| resolve_stack(&play(s, P0, &MURDER, vec![Target::Object(id)]));
    let s = murder(&s, bf(&s, P0, &GRIZZLY_BEARS));
    assert_eq!(tokens(&s, P0, "Zombie Token"), 1);
    let zombie = s.find_on_battlefield_named(P0, "Zombie Token").unwrap();
    assert_eq!(pt(&s, zombie), (2, 2));
    let s = murder(&s, zombie);
    assert_eq!(tokens(&s, P0, "Zombie Token"), 0, "a token");
    assert!(on_battlefield(&s, P0, &MAGUS_OF_THE_BRIDGE));
    let s = murder(&s, bf(&s, P1, &HILL_GIANT));
    exiled(&s, &MAGUS_OF_THE_BRIDGE);
    assert_eq!(tokens(&s, P0, "Zombie Token"), 0);
}

/// Whose graveyard it is counts, not who controlled the creature.
#[test]
fn magus_of_the_bridge_counts_a_creature_you_own() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[MAGUS_OF_THE_BRIDGE, GRIZZLY_BEARS])
        .hand(P0, &[HARMLESS_OFFERING, MURDER])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = give_away(&s, P0, bears);
    let s = resolve_stack(&play(&s, P0, &MURDER, vec![Target::Object(bears)]));
    assert_eq!(tokens(&s, P0, "Zombie Token"), 1);
    assert!(on_battlefield(&s, P0, &MAGUS_OF_THE_BRIDGE));
}

/// Dying with everything else (603.10a), it sees each of your nontoken
/// creatures, itself too; it's a new object in the graveyard, so its other
/// ability can't exile it (400.7).
#[test]
fn magus_of_the_bridge_dies_with_the_others() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[MAGUS_OF_THE_BRIDGE, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[DAMN])
        .build();
    let overload = with_alternative(AlternativeCost::Overload, Payment::from_pool());
    let s = resolve_stack(&cast(&s, P0, &DAMN, vec![], overload));
    assert_eq!(tokens(&s, P0, "Zombie Token"), 2);
    assert!(in_graveyard(&s, P0, &MAGUS_OF_THE_BRIDGE));
    assert!(s.exile.is_empty());
}

// ----- Necrogoyf

#[test]
fn necrogoyf_counts_creature_cards_and_makes_each_player_discard() {
    let board = || {
        Scenario::new()
            .battlefield(P0, &[NECROGOYF])
            .graveyard(P0, &[GRIZZLY_BEARS, FOREST])
            .graveyard(P1, &[HILL_GIANT, SERRA_ANGEL])
            .hand(P0, &[SWAMP, MURDER])
            .hand(P1, &[SWAMP, MURDER])
    };
    for (active, other) in [(P0, P1), (P1, P0)] {
        let s = at_upkeep_of(board(), active);
        assert_eq!(pt(&s, bf(&s, P0, &NECROGOYF)), (3, 4));
        let s = resolve_top(&s);
        let swamp = s.find_in_hand(active, &SWAMP).unwrap();
        let s = choose(&s, active, vec![swamp]);
        assert_eq!(s.player(active).hand.len(), 1);
        assert_eq!(s.player(other).hand.len(), 2);
    }
}

#[test]
fn necrogoyf_has_madness() {
    let s = Scenario::new()
        .permanent(P0, discarder())
        .hand(P0, &[NECROGOYF])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = discard_for_life(&s, s.find_in_hand(P0, &NECROGOYF).unwrap());
    let paid = with_alternative(AlternativeCost::Madness, Payment::from_pool());
    let s = resolve_stack(&cast_from(&s, P0, madness_offer(&s), vec![], paid).unwrap());
    assert_eq!(pt(&s, bf(&s, P0, &NECROGOYF)), (0, 4));
}

// ----- Necromancer's Familiar

#[test]
fn necromancers_familiar_is_hellbent_and_indestructible() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[NECROMANCERS_FAMILIAR])
        .hand(P0, &[FOREST])
        .hand(P1, &[FOREST])
        .mana(P0, ManaType::Black, 1)
        .build();
    let familiar = bf(&s, P0, &NECROMANCERS_FAMILIAR);
    assert!(!s.has_keyword(familiar, Keyword::Lifelink));
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    // Even while it's tapped already.
    let s = activated(
        &s,
        &NECROMANCERS_FAMILIAR,
        "indestructible",
        discarding(forest),
    )
    .unwrap();
    assert!(
        s.has_keyword(familiar, Keyword::Lifelink),
        "no cards in hand"
    );
    let s = resolve_top(&s);
    assert!(s.has_keyword(familiar, Keyword::Indestructible));
    assert!(s.object(familiar).unwrap().tapped);
}

#[test]
fn necromancers_familiar_taps() {
    let s = Scenario::new()
        .battlefield(P0, &[NECROMANCERS_FAMILIAR])
        .hand(P0, &[FOREST])
        .mana(P0, ManaType::Black, 1)
        .build();
    let forest = discarding(s.find_in_hand(P0, &FOREST).unwrap());
    let s = activated(&s, &NECROMANCERS_FAMILIAR, "indestructible", forest).unwrap();
    let familiar = bf(&s, P0, &NECROMANCERS_FAMILIAR);
    assert!(!s.object(familiar).unwrap().tapped, "not a cost");
    assert!(resolve_top(&s).object(familiar).unwrap().tapped);
}

// ----- Nested Shambler, Tragic Fall

/// X is its power as it last was on the battlefield; 0 or less makes none.
#[test]
fn nested_shambler_leaves_squirrels() {
    let dies = |counters| {
        let s = plenty(Scenario::new(), P0)
            .battlefield(P0, &[NESTED_SHAMBLER])
            .counters(P0, &NESTED_SHAMBLER, CounterKind::PlusOnePlusOne, counters)
            .hand(P0, &[MURDER, TRAGIC_FALL])
            .build();
        let target = vec![Target::Object(bf(&s, P0, &NESTED_SHAMBLER))];
        let murdered = resolve_stack(&play(&s, P0, &MURDER, target.clone()));
        let fallen = resolve_stack(&play(&s, P0, &TRAGIC_FALL, target));
        assert!(in_graveyard(&fallen, P0, &NESTED_SHAMBLER));
        assert!(
            murdered
                .permanents()
                .all(|o| o.card.name != "Squirrel Token" || o.tapped)
        );
        (
            tokens(&murdered, P0, "Squirrel Token"),
            tokens(&fallen, P0, "Squirrel Token"),
        )
    };
    assert_eq!(dies(0), (1, 0));
    assert_eq!(dies(2), (3, 0));
}

#[test]
fn tragic_fall_is_thirteen_when_hellbent() {
    let fall = |hand: &[OracleId]| {
        let s = plenty(Scenario::new(), P0)
            .hand(P0, hand)
            .battlefield(P1, &[ARCHON_OF_CRUELTY])
            .counters(P1, &ARCHON_OF_CRUELTY, CounterKind::PlusOnePlusOne, 8)
            .build();
        let archon = bf(&s, P1, &ARCHON_OF_CRUELTY);
        let s = play(&s, P0, &TRAGIC_FALL, vec![Target::Object(archon)]);
        pt(&s, archon)
    };
    assert_eq!(fall(&[TRAGIC_FALL, FOREST]), (11, 11));
    assert_eq!(fall(&[TRAGIC_FALL]), (1, 1), "instead, not as well");
}

// ----- Persist, Radiant Epicure

#[test]
fn persist_returns_a_nonlegendary_creature_with_a_counter() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[PERSIST])
        .graveyard(P0, &[SERRA_ANGEL, TOURACH_DREAD_CANTOR])
        .graveyard(P1, &[HILL_GIANT])
        .build();
    let persist = |p: PlayerId, card: &OracleId| {
        let id = s.find_in_graveyard(p, card).unwrap();
        let paid = Payment::from_pool();
        try_cast(&s, P0, &PERSIST, vec![Target::Object(id)], paid)
    };
    assert!(persist(P0, &TOURACH_DREAD_CANTOR).is_err(), "legendary");
    assert!(persist(P1, &HILL_GIANT).is_err(), "your graveyard");
    let s = resolve_top(&persist(P0, &SERRA_ANGEL).unwrap());
    let angel = bf(&s, P0, &SERRA_ANGEL);
    assert_eq!(pt(&s, angel), (3, 3));
    let object = s.object(angel).unwrap();
    assert_eq!(object.counter(&CounterKind::MinusOneMinusOne), 1);
}

#[test]
fn radiant_epicure_drains_for_each_color_spent() {
    use ManaType::*;
    let drained = |pool: &[(ManaType, u32)]| {
        let s = pool
            .iter()
            .fold(Scenario::new(), |s, (m, n)| s.mana(P0, *m, *n))
            .hand(P0, &[RADIANT_EPICURE])
            .build();
        lives(&resolve_stack(&play(&s, P0, &RADIANT_EPICURE, vec![])))
    };
    assert_eq!(drained(&[(Black, 1), (Colorless, 4)]), (21, 19));
    let all = [(White, 1), (Blue, 1), (Black, 1), (Red, 1), (Green, 1)];
    assert_eq!(drained(&all), (25, 15));
    // Not cast: no mana was spent.
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[PERSIST])
        .graveyard(P0, &[RADIANT_EPICURE])
        .build();
    let epicure = Target::Object(s.find_in_graveyard(P0, &RADIANT_EPICURE).unwrap());
    let s = resolve_stack(&play(&s, P0, &PERSIST, vec![epicure]));
    assert!(on_battlefield(&s, P0, &RADIANT_EPICURE));
    assert_eq!(lives(&s), (20, 20));
}

// ----- Profane Tutor

#[test]
fn profane_tutor_is_suspended_then_searches() {
    let s = Scenario::new()
        .hand(P0, &[PROFANE_TUTOR])
        .mana(P0, ManaType::Black, 2)
        .library(P0, &[FOREST, FOREST, FOREST, SERRA_ANGEL])
        .unknown_library(P1, 5)
        .build();
    let tutor = s.find_in_hand(P0, &PROFANE_TUTOR).unwrap();
    assert_eq!(s.characteristics(tutor).unwrap().colors, vec![Color::Black]);
    let paid = Payment::from_pool;
    assert!(
        cast_from(&s, P0, tutor, vec![], paid()).is_err(),
        "no mana cost"
    );
    let s = act(&s, GameAction::suspend(P0, tutor).payment(paid()).build());
    assert!(s.player(P0).mana_pool.is_empty());
    let time = |s: &GameState| {
        let id = exiled(s, &PROFANE_TUTOR);
        s.object(id).unwrap().counter(&CounterKind::time())
    };
    assert_eq!(time(&s), 2);
    let s = resolve_top(&to_upkeep_trigger(&s));
    assert_eq!(time(&s), 1);
    let s = resolve_stack(&to_upkeep_trigger(&s));
    let s = cast_from(&s, P0, exiled(&s, &PROFANE_TUTOR), vec![], free()).unwrap();
    let s = resolve_stack(&s);
    let angel = find_in_library(&s, P0, &SERRA_ANGEL).unwrap();
    assert!(try_choose(&s, P0, vec![]).is_err(), "a card is found");
    let s = choose(&s, P0, vec![angel]);
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
    assert!(in_graveyard(&s, P0, &PROFANE_TUTOR));
}

// ----- Sinister Starfish

#[test]
fn sinister_starfish_surveils() {
    let s = Scenario::new()
        .battlefield(P0, &[SINISTER_STARFISH])
        .library(P0, &[FOREST, SWAMP])
        .build();
    let s = activated(&s, &SINISTER_STARFISH, "Surveil", Payment::from_pool()).unwrap();
    assert!(s.object(bf(&s, P0, &SINISTER_STARFISH)).unwrap().tapped);
    let s = resolve_top(&s);
    assert_eq!(keep_all(&s).player(P0).library.len(), 2);
    let s = choose(&s, P0, vec![s.player(P0).library[0]]);
    assert!(in_graveyard(&s, P0, &FOREST));
}

// ----- Sudden Edict

/// Nobody can respond, and the opponent chooses.
#[test]
fn sudden_edict_has_split_second() {
    let s = plenty(plenty(Scenario::new(), P0), P1)
        .hand(P0, &[SUDDEN_EDICT, MURDER])
        .hand(P1, &[LIGHTNING_BOLT])
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .build();
    let paid = Payment::from_pool;
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = cast(&s, P0, &SUDDEN_EDICT, vec![Target::Player(P1)], paid());
    assert!(try_cast(&s, P0, &MURDER, vec![Target::Object(bears)], paid()).is_err());
    let passed = act(&s, GameAction::pass(P0));
    let bolt = vec![Target::Player(P0)];
    assert!(try_cast(&passed, P1, &LIGHTNING_BOLT, bolt, paid()).is_err());
    let s = choose(&resolve_top(&s), P1, vec![bears]);
    assert!(in_graveyard(&s, P1, &GRIZZLY_BEARS));
    assert!(on_battlefield(&s, P1, &SERRA_ANGEL));
}

// ----- Tizerus Charger

/// Escaping, it enters with the counter its controller chooses as it enters.
#[test]
fn tizerus_charger_escapes_with_a_chosen_counter() {
    let s = Scenario::new()
        .graveyard(P0, &[TIZERUS_CHARGER])
        .graveyard(P0, &[SWAMP; 6])
        .mana(P0, ManaType::Black, 5)
        .build();
    let card = s.find_in_graveyard(P0, &TIZERUS_CHARGER).unwrap();
    let others: Vec<ObjectId> = s.player(P0).graveyard.to_vec();
    let others: Vec<ObjectId> = others.into_iter().filter(|id| *id != card).collect();
    let escape = |cards: &[ObjectId]| {
        let paid = with_alternative(AlternativeCost::Escape, exiling(cards));
        cast_from(&s, P0, card, vec![], paid)
    };
    assert!(escape(&others[..4]).is_err());
    assert!(escape(&[&others[..4], &[card]].concat()).is_err(), "other");
    let s = escape(&others[..5]).unwrap();
    assert!(s.pending.is_none(), "not chosen as it's cast");
    let s = resolve_top(&s);
    let bigger = option(&s, P0, 0);
    let id = bf(&bigger, P0, &TIZERUS_CHARGER);
    assert_eq!(pt(&bigger, id), (4, 3));
    assert!(!bigger.has_keyword(id, Keyword::Flying));
    let flying = option(&s, P0, 1);
    let id = bf(&flying, P0, &TIZERUS_CHARGER);
    assert_eq!(pt(&flying, id), (3, 2));
    assert!(flying.has_keyword(id, Keyword::Flying));
}

/// Cast from hand or put onto the battlefield, there's no choice or counter.
#[test]
fn tizerus_charger_without_escaping() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[TIZERUS_CHARGER, PERSIST])
        .graveyard(P0, &[TIZERUS_CHARGER])
        .build();
    let s = play(&s, P0, &TIZERUS_CHARGER, vec![]);
    assert!(s.pending.is_none());
    let charger = bf(&s, P0, &TIZERUS_CHARGER);
    assert!(s.object(charger).unwrap().counters.is_empty());
    let card = s.find_in_graveyard(P0, &TIZERUS_CHARGER).unwrap();
    let s = play(&s, P0, &PERSIST, vec![Target::Object(card)]);
    assert!(s.pending.is_none());
    assert_eq!(s.find_all_on_battlefield(P0, &TIZERUS_CHARGER).len(), 2);
}

// ----- Tourach

#[test]
fn tourach_dread_cantor_kicked() {
    let cast_it = |payment| {
        let s = plenty(Scenario::new(), P0)
            .hand(P0, &[TOURACH_DREAD_CANTOR, SWORDS_TO_PLOWSHARES])
            .hand(P1, &[FOREST, SWAMP, PLAINS])
            .build();
        let s = resolve_top(&cast(&s, P0, &TOURACH_DREAD_CANTOR, vec![], payment));
        resolve_stack(&aim(&s, Target::Player(P1)))
    };
    let s = cast_it(Payment {
        additional: vec![AdditionalCost::Kicker { times: 1 }],
        ..Payment::from_pool()
    });
    assert!(s.pending.is_none(), "at random");
    assert_eq!(s.player(P1).hand.len(), 1);
    let tourach = bf(&s, P0, &TOURACH_DREAD_CANTOR);
    assert_eq!(pt(&s, tourach), (4, 3), "a counter for each card");
    let swords = try_cast(
        &s,
        P0,
        &SWORDS_TO_PLOWSHARES,
        vec![Target::Object(tourach)],
        Payment::from_pool(),
    );
    assert!(swords.is_err(), "protection from white");
    let s = cast_it(Payment::from_pool());
    assert_eq!(s.player(P1).hand.len(), 3);
    assert_eq!(pt(&s, bf(&s, P0, &TOURACH_DREAD_CANTOR)), (2, 1));
}

#[test]
fn tourachs_canticle_takes_one_chosen_and_one_random() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[TOURACHS_CANTICLE])
        .hand(P1, &[FOREST, SWAMP, PLAINS])
        .build();
    let s = play(&s, P0, &TOURACHS_CANTICLE, vec![Target::Player(P1)]);
    let forest = s.find_in_hand(P1, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(in_graveyard(&s, P1, &FOREST), "any card, a land too");
    assert!(s.pending.is_none());
    assert_eq!(s.player(P1).hand.len(), 1);
}

// ----- Underworld Hermit

#[test]
fn underworld_hermit_counts_devotion_to_black() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[UNDERWORLD_HERMIT])
        .battlefield(P0, &[BLACK_KNIGHT, SWAMP])
        .battlefield(P1, &[BLACK_KNIGHT])
        .build();
    let s = resolve_stack(&play(&s, P0, &UNDERWORLD_HERMIT, vec![]));
    assert_eq!(tokens(&s, P0, "Squirrel Token"), 4, "its own too");
}

// ----- Unmarked Grave

#[test]
fn unmarked_grave_finds_a_nonlegendary_card() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[UNMARKED_GRAVE])
        .library(P0, &[TOURACH_DREAD_CANTOR, GRIZZLY_BEARS, FOREST])
        .build();
    let s = play(&s, P0, &UNMARKED_GRAVE, vec![]);
    let find = |card: &OracleId| find_in_library(&s, P0, card).unwrap();
    assert!(try_choose(&s, P0, vec![find(&TOURACH_DREAD_CANTOR)]).is_err());
    let nothing = choose(&s, P0, vec![]);
    assert_eq!(nothing.player(P0).library.len(), 3);
    let s = choose(&s, P0, vec![find(&GRIZZLY_BEARS)]);
    assert!(in_graveyard(&s, P0, &GRIZZLY_BEARS));
    assert_eq!(s.player(P0).library.len(), 2);
}

// ----- Vermin Gorger

#[test]
fn vermin_gorger_drains_two() {
    let s = Scenario::new()
        .battlefield(P0, &[VERMIN_GORGER, GRIZZLY_BEARS])
        .build();
    let gorge = |id| activated(&s, &VERMIN_GORGER, "Sacrifice", sacrificing(id));
    assert!(gorge(bf(&s, P0, &VERMIN_GORGER)).is_err(), "another");
    let s = resolve_top(&gorge(bf(&s, P0, &GRIZZLY_BEARS)).unwrap());
    assert!(in_graveyard(&s, P0, &GRIZZLY_BEARS));
    assert_eq!(lives(&s), (22, 18));
}

// ----- World-Weary

#[test]
fn world_weary_shrinks_or_finds_a_basic_land() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[WORLD_WEARY])
        .battlefield(P1, &[ARCHON_OF_CRUELTY])
        .library(P0, &[GRIZZLY_BEARS, FOREST, CITY_OF_BRASS])
        .build();
    let archon = bf(&s, P1, &ARCHON_OF_CRUELTY);
    let enchanted = play(&s, P0, &WORLD_WEARY, vec![Target::Object(archon)]);
    assert_eq!(pt(&enchanted, archon), (2, 2));
    let s = resolve_top(&cycle(&s, P0, &WORLD_WEARY));
    assert!(in_graveyard(&s, P0, &WORLD_WEARY));
    let find = |card: &OracleId| find_in_library(&s, P0, card).unwrap();
    assert!(try_choose(&s, P0, vec![find(&CITY_OF_BRASS)]).is_err());
    let s = choose(&s, P0, vec![find(&FOREST)]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

// ----- Young Necromancer

#[test]
fn young_necromancer_exiles_two_to_reanimate() {
    let enters = |graveyard: &[OracleId]| {
        let s = plenty(Scenario::new(), P0)
            .hand(P0, &[YOUNG_NECROMANCER])
            .graveyard(P0, graveyard)
            .build();
        resolve_top(&play(&s, P0, &YOUNG_NECROMANCER, vec![]))
    };
    let s = enters(&[FOREST, SWAMP, SERRA_ANGEL]);
    let gy = |card: &OracleId| s.find_in_graveyard(P0, card).unwrap();
    let declined = pay(&s, P0, None);
    assert!(declined.stack.is_empty() && declined.pending.is_none());
    assert_eq!(declined.player(P0).graveyard.len(), 3);
    let s = pay(&s, P0, Some(exiling(&[gy(&FOREST), gy(&SWAMP)])));
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let s = aim(&s, Target::Object(angel));
    assert_eq!(s.stack.len(), 1, "a reflexive trigger: may be responded to");
    let s = resolve_top(&s);
    assert!(on_battlefield(&s, P0, &SERRA_ANGEL));
    assert_eq!(s.exile.len(), 2);
    // With one card it can't be done.
    let s = enters(&[SERRA_ANGEL]);
    let s = if s.pending.is_some() {
        pay(&s, P0, None)
    } else {
        s
    };
    assert!(s.stack.is_empty() && in_graveyard(&s, P0, &SERRA_ANGEL));
}

/// Break the Ice: a land that is snow or could produce {C} (106.7), tapped
/// or not.
#[test]
fn break_the_ice_destroys_a_land_that_is_snow_or_could_produce_colorless() {
    let s = Scenario::new()
        .hand(P0, &[BREAK_THE_ICE])
        .battlefield(
            P1,
            &[SNOW_COVERED_FOREST, FOREST, MANA_CONFLUENCE, SOL_RING],
        )
        .battlefield_tapped(P1, &[ADARKAR_WASTES])
        .mana(P0, ManaType::Black, 2)
        .build();
    let at = |card: &OracleId| {
        let target = vec![Target::Object(bf(&s, P1, card))];
        try_cast(&s, P0, &BREAK_THE_ICE, target, Payment::from_pool())
    };
    for card in [&FOREST, &MANA_CONFLUENCE, &SOL_RING] {
        assert!(at(card).is_err(), "{card}");
    }
    for card in [&SNOW_COVERED_FOREST, &ADARKAR_WASTES] {
        let s = resolve_top(&at(card).unwrap());
        assert!(in_graveyard(&s, P1, card));
    }
}

/// Overloaded for {4}{B}{B}: each such land, yours too.
#[test]
fn break_the_ice_overloaded() {
    let s = Scenario::new()
        .hand(P0, &[BREAK_THE_ICE])
        .battlefield(P0, &[WASTES, SWAMP])
        .battlefield(P1, &[SNOW_COVERED_FOREST, ADARKAR_WASTES, MANA_CONFLUENCE])
        .mana(P0, ManaType::Black, 6)
        .build();
    let overload = with_alternative(AlternativeCost::Overload, Payment::from_pool());
    let s = resolve_top(&cast(&s, P0, &BREAK_THE_ICE, vec![], overload));
    assert!(s.player(P0).mana_pool.is_empty());
    assert!(in_graveyard(&s, P0, &WASTES));
    assert!(in_graveyard(&s, P1, &SNOW_COVERED_FOREST));
    assert!(in_graveyard(&s, P1, &ADARKAR_WASTES));
    assert!(on_battlefield(&s, P0, &SWAMP));
    assert!(on_battlefield(&s, P1, &MANA_CONFLUENCE));
}

/// Rule 400.7e: the ability that triggered on the Magus's own move to an
/// opponent's graveyard finds the card there, and exiles it.
#[test]
fn magus_of_the_bridge_exiles_itself_from_an_opponents_graveyard() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[MAGUS_OF_THE_BRIDGE])
        .hand(P0, &[HARMLESS_OFFERING, MURDER])
        .build();
    let magus = bf(&s, P0, &MAGUS_OF_THE_BRIDGE);
    let s = give_away(&s, P0, magus);
    let s = resolve_top(&play(&s, P0, &MURDER, vec![Target::Object(magus)]));
    exiled(&s, &MAGUS_OF_THE_BRIDGE);
    assert_eq!(tokens(&s, P0, "Zombie Token"), 0);
    assert_eq!(tokens(&s, P1, "Zombie Token"), 0);
}

/// Killed in response, it still knows the colors spent on it (608.2h).
#[test]
fn radiant_epicure_drains_after_dying() {
    use ManaType::*;
    let s = [(White, 1), (Blue, 1), (Black, 1), (Red, 2)]
        .iter()
        .fold(Scenario::new(), |s, (m, n)| s.mana(P0, *m, *n))
        .hand(P0, &[RADIANT_EPICURE])
        .hand(P1, &[MURDER])
        .battlefield(P1, &[SWAMP, SWAMP, SWAMP])
        .build();
    let s = act(
        &play(&s, P0, &RADIANT_EPICURE, vec![]),
        GameAction::pass(P0),
    );
    let epicure = vec![Target::Object(bf(&s, P0, &RADIANT_EPICURE))];
    let lands = Payment::tap(&s.find_all_on_battlefield(P1, &SWAMP));
    let s = resolve_top(&cast(&s, P1, &MURDER, epicure, lands));
    assert!(in_graveyard(&s, P0, &RADIANT_EPICURE));
    assert_eq!(lives(&resolve_stack(&s)), (24, 16));
}

/// Both discards are discards: ruling, two cards with madness both trigger.
#[test]
fn tourachs_canticle_discards_two_cards_with_madness() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[TOURACHS_CANTICLE])
        .hand(P1, &[TERMINAL_AGONY, SKOPHOS_REAVER])
        .build();
    let s = play(&s, P0, &TOURACHS_CANTICLE, vec![Target::Player(P1)]);
    let agony = s.find_in_hand(P1, &TERMINAL_AGONY).unwrap();
    let s = choose(&s, P0, vec![agony]);
    assert!(s.player(P1).hand.is_empty());
    assert_eq!((s.stack.len(), s.exile.len()), (2, 2));

    // One card, or none: as much as possible.
    for hand in [&[FOREST][..], &[]] {
        let s = plenty(Scenario::new(), P0)
            .hand(P0, &[TOURACHS_CANTICLE])
            .hand(P1, hand)
            .build();
        let s = play(&s, P0, &TOURACHS_CANTICLE, vec![Target::Player(P1)]);
        let forests = s.player(P1).hand.to_vec();
        let s = choose_if_asked(&s, P0, forests);
        assert!(s.pending.is_none() && s.player(P1).hand.is_empty());
    }
}

/// Feast of Sanity: a card with madness is discarded too, though it goes to
/// exile (rule 702.35b).
#[test]
fn feast_of_sanity_triggers_for_a_card_with_madness() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[FEAST_OF_SANITY, CABAL_INITIATE])
        .hand(P0, &[BLAZING_ROOTWALLA])
        .build();
    let card = s.find_in_hand(P0, &BLAZING_ROOTWALLA).unwrap();
    let s = activated(&s, &CABAL_INITIATE, "Discard a card", discarding(card)).unwrap();
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = advance_until(&s, |s| lives(s) != (20, 20));
    assert_eq!(lives(&s), (21, 19));
}

/// A creature dying together with the Voidwalker is exiled; the
/// spell that destroyed them, put into the graveyard after, isn't.
#[test]
fn dauthi_voidwalker_exiles_what_dies_with_it() {
    let s = plenty(Scenario::new(), P1)
        .active_player(P1)
        .battlefield(P0, &[DAUTHI_VOIDWALKER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P1, &[DAMNATION])
        .build();
    let s = play(&s, P1, &DAMNATION, vec![]);
    assert!(in_graveyard(&s, P0, &DAUTHI_VOIDWALKER));
    assert_eq!(void_counters(&s, exiled(&s, &GRIZZLY_BEARS)), 1);
    assert!(in_graveyard(&s, P1, &DAMNATION));
}
