//! Behaviour tests for the blue Secrets of Strixhaven (SOS) cards: each
//! test casts, activates, triggers or attacks with the card and checks the
//! result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn tokens_named(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.is_token && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

/// Resolves everything on the stack (no decisions expected).
fn resolve_all(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() {
        assert!(s.pending.is_none(), "unexpected decision {:?}", s.pending);
        s = resolve_top(&s);
    }
    s
}

#[test]
fn matterbending_mage() {
    let s = Scenario::new()
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[MATTERBENDING_MAGE, WILD_HYPOTHESIS])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Blue, 3)
        .mana(P0, ManaType::Green, 2)
        .build();
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let s = cast(&s, P0, &MATTERBENDING_MAGE, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Object(lions)]);
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P1, &SAVANNAH_LIONS).is_some(), "returned");
    let mage = bf(&s, P0, &MATTERBENDING_MAGE);

    // A spell with {X} in its mana cost: it can't be blocked this turn.
    let s = cast_x(&s, P0, &WILD_HYPOTHESIS, vec![], 1, Payment::from_pool());
    assert_eq!(s.stack.len(), 2, "the cast trigger");
    let s = resolve_top(&s);
    assert!(s.cant_be_blocked(mage));
}

#[test]
fn muses_encouragement() {
    let s = Scenario::new()
        .hand(P0, &[MUSES_ENCOURAGEMENT])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MUSES_ENCOURAGEMENT,
        vec![],
        Payment::from_pool(),
    ));
    let elementals = tokens_named(&s, P0, "Elemental Token");
    assert_eq!(elementals.len(), 1);
    assert_eq!(s.power(elementals[0]), Some(3));
    assert!(s.has_keyword(elementals[0], Keyword::Flying));
    let top: Vec<ObjectId> = s.player(P0).library.iter().take(2).copied().collect();
    let s = choose(&s, P0, top);
    assert_eq!(
        s.player(P0).graveyard.len(),
        3,
        "surveil 2, then the instant"
    );
}

#[test]
fn pensive_professor() {
    // Increment: three mana is more than its power 0; the +1/+1 counter
    // draws a card.
    let s = Scenario::new()
        .battlefield(P0, &[PENSIVE_PROFESSOR])
        .hand(P0, &[QUICK_STUDY])
        .library(P0, &[FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let professor = bf(&s, P0, &PENSIVE_PROFESSOR);
    let hand = s.player(P0).hand.len();
    let s = resolve_all(&cast(&s, P0, &QUICK_STUDY, vec![], Payment::from_pool()));
    assert_eq!(
        s.object(professor)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
    assert_eq!(s.player(P0).hand.len(), hand - 1 + 2 + 1);
}

#[test]
fn brush_off() {
    // {1}{U} less when it targets an instant or sorcery spell: {U}{U}.
    let s = Scenario::new()
        .hand(P1, &[QUICK_STUDY])
        .hand(P0, &[BRUSH_OFF])
        .mana(P1, ManaType::Blue, 3)
        .mana(P0, ManaType::Blue, 2)
        .active_player(P1)
        .build();
    let s = cast(&s, P1, &QUICK_STUDY, vec![], Payment::from_pool());
    let study = s.stack.last().unwrap().source_object();
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let s = cast(
        &s,
        P0,
        &BRUSH_OFF,
        vec![Target::Object(study)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &QUICK_STUDY).is_some(), "countered");
}

#[test]
fn echocasting_symposium() {
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL])
        .hand(P0, &[ECHOCASTING_SYMPOSIUM])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let angel = bf(&s, P0, &SERRA_ANGEL);
    let s = cast(
        &s,
        P0,
        &ECHOCASTING_SYMPOSIUM,
        vec![Target::Player(P1), Target::Object(angel)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let copies = tokens_named(&s, P1, "Serra Angel");
    assert_eq!(copies.len(), 1, "the target player creates it");
    exiled(&s, &ECHOCASTING_SYMPOSIUM);
}

#[test]
fn fractalize() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[FRACTALIZE])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = cast_x(
        &s,
        P0,
        &FRACTALIZE,
        vec![Target::Object(angel)],
        2,
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let c = s.characteristics(angel).unwrap();
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(3), Some(3)));
    assert_eq!(c.subtypes, vec!["Fractal".to_string()]);
    assert_eq!(c.colors, vec![Color::Green, Color::Blue]);
    assert!(s.has_keyword(angel, Keyword::Flying), "keeps its abilities");
    // Until end of turn.
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert_eq!(s.power(angel), Some(4));
}

#[test]
fn mathemagics() {
    // X = 2: 2² = 4 cards.
    let s = Scenario::new()
        .hand(P0, &[MATHEMAGICS])
        .library(P1, &[FOREST; 6])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let s = cast_x(
        &s,
        P0,
        &MATHEMAGICS,
        vec![Target::Player(P1)],
        2,
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).hand.len(), 4);
}

fn names(s: &GameState, ids: &[ObjectId]) -> Vec<String> {
    ids.iter()
        .map(|id| s.object(*id).unwrap().card.name.clone())
        .collect()
}

#[test]
fn flow_state() {
    // One card to hand, the other two on the bottom in the order chosen;
    // with an instant and a sorcery in the graveyard, two to hand.
    let s = Scenario::new()
        .hand(P0, &[FLOW_STATE])
        .library(P0, &[QUICK_STUDY, SAVANNAH_LIONS, BEAR_CUB, FOREST])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &FLOW_STATE, vec![], Payment::from_pool()));
    let study = s.player(P0).library[0];
    let s = choose(&s, P0, vec![study]);
    let rest: Vec<ObjectId> = s.player(P0).library[..2].to_vec();
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::OrderCards { bottom: true, .. },
            ..
        })
    ));
    // Bear Cub higher than Savannah Lions.
    let s = choose(&s, P0, vec![rest[1], rest[0]]);
    assert_eq!(
        names(&s, &s.player(P0).library),
        vec!["Forest", "Bear Cub", "Savannah Lions"]
    );
    assert!(s.find_in_hand(P0, &QUICK_STUDY).is_some());

    let s = Scenario::new()
        .hand(P0, &[FLOW_STATE])
        .graveyard(P0, &[QUICK_STUDY, DECORUM_DISSERTATION])
        .library(P0, &[SAVANNAH_LIONS, BEAR_CUB, FOREST])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &FLOW_STATE, vec![], Payment::from_pool()));
    let two: Vec<ObjectId> = s.player(P0).library[..2].to_vec();
    let s = choose(&s, P0, two);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert!(s.pending.is_none(), "one card left: no order to choose");
}

#[test]
fn harmonized_trio() {
    let s = Scenario::new()
        .battlefield(P0, &[HARMONIZED_TRIO_BRAINSTORM, SAVANNAH_LIONS, BEAR_CUB])
        .library(P0, &[FOREST, SAVANNAH_LIONS, BEAR_CUB, FOREST])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let trio = bf(&s, P0, &HARMONIZED_TRIO_BRAINSTORM);
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = activate(
        &s,
        P0,
        trio,
        0,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Tap(vec![lions, bear])],
            ..Payment::default()
        },
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(is_prepared(&s, trio));
    // Brainstorm: draw three, put two back in the order chosen.
    let s = resolve_top(&cast_prepared(&s, P0, trio, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 3);
    let back: Vec<ObjectId> = s.player(P0).hand[..2].to_vec();
    let top_name = s.object(back[1]).unwrap().card.name.clone();
    let s = choose(&s, P0, back.clone());
    let s = choose(&s, P0, vec![back[1], back[0]]);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).library.len(), 3);
    assert_eq!(
        s.object(s.player(P0).library[0]).unwrap().card.name,
        top_name
    );
}

#[test]
fn divergent_equation() {
    // Up to X targets (X = 2), then it exiles itself.
    let s = Scenario::new()
        .hand(P0, &[DIVERGENT_EQUATION])
        .graveyard(P0, &[QUICK_STUDY, MUSES_ENCOURAGEMENT, FLOW_STATE])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let yard: Vec<Target> = s
        .player(P0)
        .graveyard
        .iter()
        .map(|id| Target::Object(*id))
        .collect();
    let card = s.find_in_hand(P0, &DIVERGENT_EQUATION).unwrap();
    let cast_with = |targets: Vec<Target>| {
        apply(
            &s,
            GameAction::cast(P0, card).targets(targets).x(2).build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(cast_with(yard.clone()).is_err(), "three is more than X");
    let s = resolve_top(&cast_with(yard[..2].to_vec()).unwrap());
    assert!(s.find_in_hand(P0, &QUICK_STUDY).is_some());
    assert!(s.find_in_hand(P0, &MUSES_ENCOURAGEMENT).is_some());
    assert!(s.find_in_graveyard(P0, &FLOW_STATE).is_some());
    exiled(&s, &DIVERGENT_EQUATION);
}

#[test]
fn mana_sculpt() {
    // Countering a five-mana spell while controlling a Wizard: {C}{C}{C}{C}{C}
    // at the beginning of P0's next main phase.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[MATTERBENDING_MAGE])
        .hand(P1, &[MUSES_ENCOURAGEMENT])
        .hand(P0, &[MANA_SCULPT])
        .library(P0, &[FOREST; 3])
        .library(P1, &[FOREST; 3])
        .mana(P1, ManaType::Blue, 5)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = cast(&s, P1, &MUSES_ENCOURAGEMENT, vec![], Payment::from_pool());
    let spell = s.stack.last().unwrap().source_object();
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let s = cast(
        &s,
        P0,
        &MANA_SCULPT,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(
        s.find_in_graveyard(P1, &MUSES_ENCOURAGEMENT).is_some(),
        "countered"
    );
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).mana_pool.total(), 5);
}

#[test]
fn tester_of_the_tangential() {
    // Pay {X} = 2 at the beginning of combat: move two of its three +1/+1
    // counters onto another creature.
    let s = Scenario::new()
        .battlefield(P0, &[TESTER_OF_THE_TANGENTIAL, SAVANNAH_LIONS])
        .counters(
            P0,
            &TESTER_OF_THE_TANGENTIAL,
            CounterKind::PlusOnePlusOne,
            3,
        )
        .library(P0, &[FOREST; 3])
        .library(P1, &[FOREST; 3])
        .build();
    let tester = bf(&s, P0, &TESTER_OF_THE_TANGENTIAL);
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::BeginningOfCombat && !s.stack.is_empty()
    });
    let s = Scenario::new().mana(P0, ManaType::Blue, 2).add_to(&s);
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::from_pool()));
    let s = choose_targets(&s, P0, vec![Target::Object(lions)]);
    let s = resolve_top(&s);
    let plus = |id| s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne);
    assert_eq!(plus(tester), 1);
    assert_eq!(plus(lions), 2);
}

fn stuns(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .unwrap()
        .counter(&CounterKind::Named("stun".into()))
}

fn pt(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

/// Answers a pending trigger target choice, if one is asked for.
fn targets_if_asked(s: &GameState, player: PlayerId, targets: Vec<Target>) -> GameState {
    match s.pending {
        Some(Decision::TriggerTargets { .. }) => choose_targets(s, player, targets),
        _ => s.clone(),
    }
}

/// The candidates of a pending `ChooseCards`.
fn card_candidates(s: &GameState) -> Vec<ObjectId> {
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected a card choice, got {other:?}"),
    }
}

/// The cards in P0's hand other than Quick Study, after drawing two of
/// them (a discard of two is pending).
fn drawn_cards(s: &GameState) -> Vec<ObjectId> {
    let hand = s.player(P0).hand.clone();
    assert_eq!(hand.len(), 3);
    hand.into_iter()
        .filter(|id| s.object(*id).unwrap().card.oracle_id != Some(QUICK_STUDY))
        .collect()
}

/// Casts the prepared copy of `permanent`'s spell with a value for X.
fn cast_prepared_x(
    s: &GameState,
    player: PlayerId,
    permanent: ObjectId,
    targets: Vec<Target>,
    x: u32,
) -> GameState {
    let card = prepared_copy(s, permanent);
    apply(
        s,
        GameAction::cast(player, card).targets(targets).x(x).build(),
        &ApplyFlags::NONE,
    )
    .unwrap_or_else(|e| panic!("{e}"))
}

#[test]
fn banishing_betrayal() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL, FOREST])
        .hand(P0, &[BANISHING_BETRAYAL])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let forest = bf(&s, P1, &FOREST);
    assert!(
        try_cast(
            &s,
            P0,
            &BANISHING_BETRAYAL,
            vec![Target::Object(forest)],
            Payment::from_pool()
        )
        .is_err(),
        "nonland"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &BANISHING_BETRAYAL,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P1, &SERRA_ANGEL).is_some());
    // Surveil 1: into the graveyard.
    let top = s.player(P0).library[0];
    let s = choose(&s, P0, vec![top]);
    assert_eq!(
        s.player(P0).graveyard.len(),
        2,
        "the surveilled card and the instant"
    );
}

#[test]
fn campus_composer() {
    let s = Scenario::new()
        .hand(P0, &[CAMPUS_COMPOSER_AQUEOUS_ARIA])
        .mana(P0, ManaType::Blue, 9)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CAMPUS_COMPOSER_AQUEOUS_ARIA,
        vec![],
        Payment::from_pool(),
    ));
    let composer = bf(&s, P0, &CAMPUS_COMPOSER_AQUEOUS_ARIA);
    assert!(is_prepared(&s, composer), "enters prepared");
    assert!(format!("{:?}", s.abilities_of(composer)).contains("Ward {2}"));
    let s = resolve_top(&cast_prepared(&s, P0, composer, vec![], Payment::from_pool()).unwrap());
    let elementals = tokens_named(&s, P0, "Elemental Token");
    assert_eq!(elementals.len(), 1);
    assert_eq!(pt(&s, elementals[0]), (Some(3), Some(3)));
    assert!(s.has_keyword(elementals[0], Keyword::Flying));
    assert!(!is_prepared(&s, composer));
}

#[test]
fn chase_inspiration() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[CHASE_INSPIRATION])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let bear = bf(&s, P1, &BEAR_CUB);
    assert!(
        try_cast(
            &s,
            P0,
            &CHASE_INSPIRATION,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err(),
        "a creature you control"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &CHASE_INSPIRATION,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    ));
    assert_eq!(pt(&s, lions), (Some(2), Some(4)));
    assert!(s.has_keyword(lions, Keyword::Hexproof));
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert_eq!(pt(&s, lions), (Some(2), Some(1)));
    assert!(!s.has_keyword(lions, Keyword::Hexproof));
}

#[test]
fn deluge_virtuoso() {
    let s = Scenario::new()
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[DELUGE_VIRTUOSO, QUICK_STUDY, MUSES_ENCOURAGEMENT])
        .library(P0, &[FOREST; 4])
        .mana(P0, ManaType::Blue, 11)
        .build();
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &DELUGE_VIRTUOSO,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(lions)]);
    let s = resolve_top(&s);
    assert!(s.object(lions).unwrap().tapped);
    assert_eq!(stuns(&s, lions), 1);
    let virtuoso = bf(&s, P0, &DELUGE_VIRTUOSO);

    // Opus with three mana: +1/+1.
    let s = resolve_top(&cast(&s, P0, &QUICK_STUDY, vec![], Payment::from_pool()));
    assert_eq!(pt(&s, virtuoso), (Some(3), Some(3)));
    let s = resolve_top(&s);
    // With five: +2/+2 instead.
    let s = resolve_top(&cast(
        &s,
        P0,
        &MUSES_ENCOURAGEMENT,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(pt(&s, virtuoso), (Some(5), Some(5)));
}

fn emeritus_id(s: &GameState) -> ObjectId {
    bf(s, P0, &EMERITUS_OF_IDEATION_ANCESTRAL_RECALL)
}

#[test]
fn emeritus_of_ideation() {
    let setup = |yard: usize| {
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[EMERITUS_OF_IDEATION_ANCESTRAL_RECALL])
            .graveyard(P0, &vec![FOREST; yard])
            .library(P1, &[FOREST; 3])
            .mana(P0, ManaType::Blue, 1)
            .build()
    };
    // Nine cards: exile eight and it becomes prepared.
    let s = setup(9);
    let emeritus = emeritus_id(&s);
    assert!(s.has_keyword(emeritus, Keyword::Flying));
    let s = resolve_top(&attack(&s, P0, &[emeritus], P1));
    let s = option(&s, P0, 1);
    let yard = card_candidates(&s);
    assert_eq!(yard.len(), 9);
    let s = choose(&s, P0, yard[..8].to_vec());
    assert_eq!(s.player(P0).graveyard.len(), 1);
    assert!(is_prepared(&s, emeritus));
    assert_eq!(s.exile.len(), 8 + 1, "eight cards and the prepared copy");
    // Ancestral Recall: target player draws three cards.
    let s = resolve_top(
        &cast_prepared(
            &s,
            P0,
            emeritus,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).hand.len(), 3);

    // Declining keeps the cards.
    let s = setup(9);
    let s = resolve_top(&attack(&s, P0, &[emeritus_id(&s)], P1));
    let s = option(&s, P0, 0);
    assert_eq!(s.player(P0).graveyard.len(), 9);
    assert!(!is_prepared(&s, emeritus_id(&s)));

    // Seven cards: the cost can't be paid, nothing is asked.
    let s = setup(7);
    let s = resolve_top(&attack(&s, P0, &[emeritus_id(&s)], P1));
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert_eq!(s.player(P0).graveyard.len(), 7);
    assert!(!is_prepared(&s, emeritus_id(&s)));
}

#[test]
fn encouraging_aviator() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ENCOURAGING_AVIATOR_JUMP, BEAR_CUB])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let aviator = bf(&s, P0, &ENCOURAGING_AVIATOR_JUMP);
    let bear = bf(&s, P0, &BEAR_CUB);
    assert!(s.has_keyword(aviator, Keyword::Flying));
    assert!(!is_prepared(&s, aviator));
    let s = resolve_top(&attack(&s, P0, &[aviator], P1));
    assert!(is_prepared(&s, aviator), "attacking prepares it");
    // Jump: target creature gains flying until end of turn.
    let s = resolve_top(
        &cast_prepared(
            &s,
            P0,
            aviator,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.has_keyword(bear, Keyword::Flying));
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert!(!s.has_keyword(bear, Keyword::Flying));
}

#[test]
fn exhibition_tidecaller() {
    let s = Scenario::new()
        .battlefield(P0, &[EXHIBITION_TIDECALLER])
        .hand(P0, &[QUICK_STUDY, MUSES_ENCOURAGEMENT])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 15])
        .mana(P0, ManaType::Blue, 8)
        .build();
    // Three mana: target player mills three.
    let s = cast(&s, P0, &QUICK_STUDY, vec![], Payment::from_pool());
    let s = targets_if_asked(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).graveyard.len(), 3);
    let s = resolve_top(&s);
    // Five mana: ten instead.
    let s = cast(&s, P0, &MUSES_ENCOURAGEMENT, vec![], Payment::from_pool());
    let s = targets_if_asked(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).graveyard.len(), 13);
}

#[test]
fn fractal_anomaly() {
    // Two cards drawn this turn: a 2/2 Fractal.
    let s = Scenario::new()
        .hand(P0, &[QUICK_STUDY, FRACTAL_ANOMALY])
        .library(P0, &[FOREST; 2])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &QUICK_STUDY, vec![], Payment::from_pool()));
    let s = resolve_top(&cast(
        &s,
        P0,
        &FRACTAL_ANOMALY,
        vec![],
        Payment::from_pool(),
    ));
    let fractals = tokens_named(&s, P0, "Fractal Token");
    assert_eq!(fractals.len(), 1);
    assert_eq!(pt(&s, fractals[0]), (Some(2), Some(2)));
    let c = s.characteristics(fractals[0]).unwrap();
    assert_eq!(c.colors, vec![Color::Green, Color::Blue]);
}

#[test]
fn homesickness() {
    let s = Scenario::new()
        .battlefield(P1, &[SAVANNAH_LIONS, BEAR_CUB])
        .hand(P0, &[HOMESICKNESS])
        .library(P1, &[FOREST; 2])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let bear = bf(&s, P1, &BEAR_CUB);
    let s2 = resolve_top(&cast(
        &s,
        P0,
        &HOMESICKNESS,
        vec![
            Target::Player(P1),
            Target::Object(lions),
            Target::Object(bear),
        ],
        Payment::from_pool(),
    ));
    assert_eq!(s2.player(P1).hand.len(), 2);
    for c in [lions, bear] {
        assert!(s2.object(c).unwrap().tapped);
        assert_eq!(stuns(&s2, c), 1);
    }
    // Up to two: just one.
    let s = resolve_top(&cast(
        &s,
        P0,
        &HOMESICKNESS,
        vec![Target::Player(P1), Target::Object(lions)],
        Payment::from_pool(),
    ));
    assert_eq!(stuns(&s, lions), 1);
    assert_eq!(stuns(&s, bear), 0);
    assert!(!s.object(bear).unwrap().tapped);
}

#[test]
fn hydro_channeler() {
    let s = Scenario::new()
        .battlefield(P0, &[HYDRO_CHANNELER, SAVANNAH_LIONS])
        .hand(P0, &[EXHIBITION_TIDECALLER, CHASE_INSPIRATION])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let channeler = bf(&s, P0, &HYDRO_CHANNELER);
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    // {T}: Add {U}, only for instants and sorceries.
    let s1 = activate(&s, P0, channeler, 0, vec![], Payment::default()).unwrap();
    let blue: Vec<_> = s1
        .player(P0)
        .mana_pool
        .units
        .iter()
        .filter(|u| u.kind == ManaType::Blue)
        .collect();
    assert_eq!(blue.len(), 1);
    assert!(blue[0].restriction.is_some());
    assert!(
        try_cast(
            &s1,
            P0,
            &EXHIBITION_TIDECALLER,
            vec![],
            Payment::from_pool()
        )
        .is_err(),
        "not for a creature spell"
    );
    let s1 = resolve_top(&cast(
        &s1,
        P0,
        &CHASE_INSPIRATION,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    ));
    assert_eq!(s1.toughness(lions), Some(4), "spent on an instant");

    // {1}, {T}: one mana of any color, with the same restriction.
    let s2 =
        activate_for_mana(&s, P0, channeler, 1, Payment::from_pool(), ManaType::Green).unwrap();
    let units = &s2.player(P0).mana_pool.units;
    assert_eq!(units.len(), 1, "the {{1}} was paid");
    assert_eq!(units[0].kind, ManaType::Green);
    assert!(units[0].restriction.is_some());
}

#[test]
fn jadzi_steward_of_fate() {
    let s = Scenario::new()
        .hand(P0, &[JADZI_STEWARD_OF_FATE_ORACLES_GIFT, QUICK_STUDY])
        .library(P0, &[SAVANNAH_LIONS, BEAR_CUB, FOREST])
        .mana(P0, ManaType::Blue, 8)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &JADZI_STEWARD_OF_FATE_ORACLES_GIFT,
        vec![],
        Payment::from_pool(),
    ));
    let jadzi = bf(&s, P0, &JADZI_STEWARD_OF_FATE_ORACLES_GIFT);
    assert!(is_prepared(&s, jadzi));
    // Draw two, then discard two.
    let s = resolve_top(&s);
    let drawn = drawn_cards(&s);
    let s = choose(&s, P0, drawn);
    assert_eq!(s.player(P0).hand.len(), 1, "Quick Study stays");
    assert_eq!(s.player(P0).graveyard.len(), 2);

    // Oracle's Gift with X = 2: two Fractals, each with two counters.
    let s = resolve_top(&cast_prepared_x(&s, P0, jadzi, vec![], 2));
    let fractals = tokens_named(&s, P0, "Fractal Token");
    assert_eq!(fractals.len(), 2);
    for f in fractals {
        assert_eq!(pt(&s, f), (Some(2), Some(2)));
    }
}

#[test]
fn landscape_painter() {
    let s = Scenario::new()
        .hand(P0, &[LANDSCAPE_PAINTER_VIBRANT_IDEA])
        .library(P0, &[FOREST; 2])
        .mana(P0, ManaType::Blue, 7)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LANDSCAPE_PAINTER_VIBRANT_IDEA,
        vec![],
        Payment::from_pool(),
    ));
    let painter = bf(&s, P0, &LANDSCAPE_PAINTER_VIBRANT_IDEA);
    assert!(is_prepared(&s, painter));
    let s = resolve_top(&cast_prepared(&s, P0, painter, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 2, "Vibrant Idea draws two");
}

#[test]
fn muse_seeker() {
    let s = Scenario::new()
        .battlefield(P0, &[MUSE_SEEKER])
        .hand(P0, &[QUICK_STUDY, MUSES_ENCOURAGEMENT])
        .library(P0, &[FOREST; 6])
        .mana(P0, ManaType::Blue, 8)
        .build();
    // Three mana: draw, then discard.
    let s = resolve_top(&cast(&s, P0, &QUICK_STUDY, vec![], Payment::from_pool()));
    assert_eq!(
        s.player(P0).hand.len(),
        2,
        "Muse's Encouragement and the draw"
    );
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert_eq!(s.player(P0).hand.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 3);
    // Five mana: no discard.
    let s = resolve_top(&cast(
        &s,
        P0,
        &MUSES_ENCOURAGEMENT,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert_eq!(s.player(P0).hand.len(), 3);
}

#[test]
fn orysa_tide_choreographer() {
    // Total toughness 10: costs {3} less, {1}{U}.
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL, AEGIS_TURTLE, SAVANNAH_LIONS])
        .hand(P0, &[ORYSA_TIDE_CHOREOGRAPHER])
        .library(P0, &[FOREST; 2])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ORYSA_TIDE_CHOREOGRAPHER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 2, "enters: draw two");

    // Nine: the full {4}{U}.
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL, AEGIS_TURTLE])
        .hand(P0, &[ORYSA_TIDE_CHOREOGRAPHER])
        .mana(P0, ManaType::Blue, 2)
        .build();
    assert!(
        try_cast(
            &s,
            P0,
            &ORYSA_TIDE_CHOREOGRAPHER,
            vec![],
            Payment::from_pool()
        )
        .is_err()
    );
}

#[test]
fn procrastinate() {
    let s = Scenario::new()
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[PROCRASTINATE])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &PROCRASTINATE,
        vec![Target::Object(lions)],
        2,
        Payment::from_pool(),
    ));
    assert!(s.object(lions).unwrap().tapped);
    assert_eq!(stuns(&s, lions), 4, "twice X");
}

#[test]
fn run_behind() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P1, &[SAVANNAH_LIONS, BEAR_CUB])
        .library(P1, &[FOREST, FOREST])
        .hand(P0, &[RUN_BEHIND])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = attack(&s, P1, &[lions], P0);
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &RUN_BEHIND,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err(),
        "not attacking: the full {{3}}{{U}}"
    );
    // {1} less: {2}{U}. Its owner chooses.
    let s = resolve_top(&cast(
        &s,
        P0,
        &RUN_BEHIND,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    ));
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            player: P1,
            choice: EffectChoice::TopOrBottom { .. },
            ..
        })
    ));
    let bottom = option(&s, P1, 1);
    let last = *bottom.player(P1).library.last().unwrap();
    assert_eq!(
        bottom.object(last).unwrap().card.oracle_id,
        Some(SAVANNAH_LIONS)
    );
    let top = option(&s, P1, 0);
    let first = top.player(P1).library[0];
    assert_eq!(
        top.object(first).unwrap().card.oracle_id,
        Some(SAVANNAH_LIONS)
    );
}

#[test]
fn skycoach_conductor() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SAVANNAH_LIONS])
        .hand(P0, &[SKYCOACH_CONDUCTOR_ALL_ABOARD])
        .mana(P0, ManaType::Blue, 4)
        .build();
    // Flash: cast on the opponent's turn.
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let s = cast(
        &s,
        P0,
        &SKYCOACH_CONDUCTOR_ALL_ABOARD,
        vec![],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let conductor = bf(&s, P0, &SKYCOACH_CONDUCTOR_ALL_ABOARD);
    assert!(is_prepared(&s, conductor));
    assert!(s.has_keyword(conductor, Keyword::Flying));
    assert!(s.has_keyword(conductor, Keyword::Vigilance));
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    // Priority is back with the active player.
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    assert!(
        cast_prepared(
            &s,
            P0,
            conductor,
            vec![Target::Object(conductor)],
            Payment::from_pool()
        )
        .is_err(),
        "a Pilot"
    );
    let s = resolve_top(
        &cast_prepared(
            &s,
            P0,
            conductor,
            vec![Target::Object(lions)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let back = bf(&s, P0, &SAVANNAH_LIONS);
    assert_ne!(back, lions, "a new object (rule 400.7)");
    assert!(s.exile.is_empty());
}

#[test]
fn spellbook_seeker() {
    let s = Scenario::new()
        .hand(P0, &[SPELLBOOK_SEEKER_CAREFUL_STUDY, QUICK_STUDY])
        .library(P0, &[FOREST; 2])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SPELLBOOK_SEEKER_CAREFUL_STUDY,
        vec![],
        Payment::from_pool(),
    ));
    let seeker = bf(&s, P0, &SPELLBOOK_SEEKER_CAREFUL_STUDY);
    assert!(is_prepared(&s, seeker));
    assert!(s.has_keyword(seeker, Keyword::Flying));
    // Careful Study: draw two, then discard two.
    let s = resolve_top(&cast_prepared(&s, P0, seeker, vec![], Payment::from_pool()).unwrap());
    let drawn = drawn_cards(&s);
    let s = choose(&s, P0, drawn);
    assert_eq!(s.player(P0).hand.len(), 1, "Quick Study stays");
    assert_eq!(s.player(P0).graveyard.len(), 2);
}

#[test]
fn textbook_tabulator() {
    let s = Scenario::new()
        .hand(P0, &[TEXTBOOK_TABULATOR, QUICK_STUDY])
        .library(P0, &[FOREST, SAVANNAH_LIONS, BEAR_CUB, FOREST])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TEXTBOOK_TABULATOR,
        vec![],
        Payment::from_pool(),
    ));
    let tabulator = bf(&s, P0, &TEXTBOOK_TABULATOR);
    // Enters: surveil 2, the Forest to the graveyard.
    let s = resolve_top(&s);
    let top = s.player(P0).library[0];
    let s = choose(&s, P0, vec![top]);
    assert_eq!(s.player(P0).graveyard.len(), 1);
    // Increment: three mana is more than its power 0.
    let s = resolve_top(&cast(&s, P0, &QUICK_STUDY, vec![], Payment::from_pool()));
    assert_eq!(
        s.object(tabulator)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
}

#[test]
fn wisdom_of_ages() {
    let s = Scenario::new()
        .hand(P0, &[WISDOM_OF_AGES])
        .graveyard(P0, &[QUICK_STUDY, FLOW_STATE, SAVANNAH_LIONS])
        .mana(P0, ManaType::Blue, 7)
        .build();
    assert_eq!(s.max_hand_size(P0), Some(7));
    let s = resolve_top(&cast(&s, P0, &WISDOM_OF_AGES, vec![], Payment::from_pool()));
    assert!(s.find_in_hand(P0, &QUICK_STUDY).is_some());
    assert!(s.find_in_hand(P0, &FLOW_STATE).is_some());
    assert!(s.find_in_graveyard(P0, &SAVANNAH_LIONS).is_some());
    exiled(&s, &WISDOM_OF_AGES);
    assert_eq!(
        s.max_hand_size(P0).unwrap_or(usize::MAX),
        usize::MAX,
        "no maximum hand size"
    );
}
