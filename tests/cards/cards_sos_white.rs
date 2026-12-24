//! Behaviour tests for the white Secrets of Strixhaven (SOS) cards: each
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
fn eager_glyphmage() {
    let s = Scenario::new()
        .hand(P0, &[EAGER_GLYPHMAGE])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_all(&cast(
        &s,
        P0,
        &EAGER_GLYPHMAGE,
        vec![],
        Payment::from_pool(),
    ));
    let inklings = tokens_named(&s, P0, "Inkling Token");
    assert_eq!(inklings.len(), 1);
    let c = s.characteristics(inklings[0]).unwrap();
    assert_eq!((c.power, c.toughness), (Some(1), Some(1)));
    assert_eq!(c.colors, vec![Color::White, Color::Black]);
    assert!(s.has_keyword(inklings[0], Keyword::Flying));
}

#[test]
fn owlin_historian() {
    // Two cards leaving the graveyard at once: +1/+1 once (rule 603.2c).
    let s = Scenario::new()
        .battlefield(P0, &[OWLIN_HISTORIAN])
        .graveyard(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .hand(P0, &[PULL_FROM_THE_GRAVE])
        .mana(P0, ManaType::Black, 3)
        .build();
    let owl = bf(&s, P0, &OWLIN_HISTORIAN);
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let grizzly = s.find_in_graveyard(P0, &SAVANNAH_LIONS).unwrap();
    let s = cast(
        &s,
        P0,
        &PULL_FROM_THE_GRAVE,
        vec![Target::Object(bear), Target::Object(grizzly)],
        Payment::from_pool(),
    );
    let s = resolve_all(&s);
    assert_eq!(s.power(owl), Some(3));
    assert_eq!(s.toughness(owl), Some(4));
}

#[test]
fn spiritcall_enthusiast() {
    // A token entering makes it prepared (even one that then dies); the
    // prepare spell gives one or two creatures +2/+2.
    let s = Scenario::new()
        .battlefield(P0, &[SPIRITCALL_ENTHUSIAST_SCROLLBOOST, BEAR_CUB])
        .hand(P0, &[WILD_HYPOTHESIS])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 2)
        .build();
    let cat = bf(&s, P0, &SPIRITCALL_ENTHUSIAST_SCROLLBOOST);
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = cast_x(&s, P0, &WILD_HYPOTHESIS, vec![], 0, Payment::from_pool());
    let s = resolve_top(&s);
    let s = keep_all(&s);
    assert_eq!(s.stack.len(), 1, "one trigger");
    let s = resolve_top(&s);
    assert!(is_prepared(&s, cat));

    let s = cast_prepared(
        &s,
        P0,
        cat,
        vec![Target::Object(cat), Target::Object(bear)],
        Payment::from_pool(),
    )
    .unwrap();
    assert!(!is_prepared(&s, cat));
    let s = resolve_top(&s);
    assert_eq!(s.power(cat), Some(5));
    assert_eq!(s.toughness(bear), Some(4));
}

#[test]
fn joined_researchers() {
    // At each end step, if an opponent has more cards in hand: prepared.
    let s = Scenario::new()
        .battlefield(P0, &[JOINED_RESEARCHERS_SECRET_RENDEZVOUS])
        .hand(P1, &[FOREST])
        .library(P0, &[FOREST; 8])
        .library(P1, &[FOREST; 8])
        .build();
    let researchers = bf(&s, P0, &JOINED_RESEARCHERS_SECRET_RENDEZVOUS);
    assert!(s.has_keyword(researchers, Keyword::FirstStrike));
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert!(is_prepared(&s, researchers));

    // Secret Rendezvous: you and target opponent each draw three.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain && s.stack.is_empty()
    });
    let s = Scenario::new().mana(P0, ManaType::White, 3).add_to(&s);
    let (mine, theirs) = (s.player(P0).hand.len(), s.player(P1).hand.len());
    let s = cast_prepared(
        &s,
        P0,
        researchers,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), mine + 3);
    assert_eq!(s.player(P1).hand.len(), theirs + 3);
}

#[test]
fn soaring_stoneglider() {
    // Exile two cards from your graveyard, or pay {1}{W} more.
    let base = Scenario::new()
        .hand(P0, &[SOARING_STONEGLIDER])
        .graveyard(P0, &[FOREST, SAVANNAH_LIONS, BEAR_CUB]);
    let s = base.clone().mana(P0, ManaType::White, 3).build();
    let yard = s.player(P0).graveyard.clone();
    let exiling = Payment {
        additional: vec![
            AdditionalCost::Exile(yard[0]),
            AdditionalCost::Exile(yard[1]),
        ],
        ..Payment::default()
    };
    let s2 = cast(&s, P0, &SOARING_STONEGLIDER, vec![], exiling);
    assert_eq!(s2.exile.len(), 2);
    let one = Payment {
        additional: vec![AdditionalCost::Exile(yard[0])],
        ..Payment::default()
    };
    assert!(
        try_cast(&s, P0, &SOARING_STONEGLIDER, vec![], one).is_err(),
        "two, not one"
    );
    // Three mana isn't enough without exiling; five is.
    assert!(try_cast(&s, P0, &SOARING_STONEGLIDER, vec![], Payment::from_pool()).is_err());
    let s = base.mana(P0, ManaType::White, 5).build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SOARING_STONEGLIDER,
        vec![],
        Payment::from_pool(),
    ));
    let bird = bf(&s, P0, &SOARING_STONEGLIDER);
    assert!(s.has_keyword(bird, Keyword::Flying) && s.has_keyword(bird, Keyword::Vigilance));
    assert_eq!(s.player(P0).graveyard.len(), 3);
}

fn counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Casts the card from `player`'s graveyard with flashback, paying from
/// the pool.
fn cast_flashback(
    s: &GameState,
    player: PlayerId,
    card: &OracleId,
    targets: Vec<Target>,
) -> GameState {
    let id = s.find_in_graveyard(player, card).unwrap();
    let payment = Payment {
        alternative: Some(AlternativeCost::Flashback),
        ..Payment::from_pool()
    };
    cast_from(s, player, id, targets, payment).unwrap()
}

/// The player asked by the pending effect choice.
fn chooser(s: &GameState) -> PlayerId {
    match &s.pending {
        Some(Decision::EffectChoice { player, .. }) => *player,
        other => panic!("expected an effect choice, got {other:?}"),
    }
}

fn rejects_targets(s: &GameState, targets: Vec<Target>) -> bool {
    apply(
        s,
        GameAction::ChooseTargets {
            player: P0,
            targets,
        },
        &ApplyFlags::NONE,
    )
    .is_err()
}

#[test]
fn ajanis_response() {
    // {3} less if it targets a tapped creature.
    let s = Scenario::new()
        .battlefield_tapped(P1, &[SERRA_ANGEL])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[AJANIS_RESPONSE])
        .mana(P0, ManaType::White, 2)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let bear = bf(&s, P1, &BEAR_CUB);
    assert!(
        try_cast(
            &s,
            P0,
            &AJANIS_RESPONSE,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err(),
        "an untapped creature: full price"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &AJANIS_RESPONSE,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

#[test]
fn antiquities_on_the_loose() {
    // From hand: two Spirits, no counters.
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[ANTIQUITIES_ON_THE_LOOSE])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ANTIQUITIES_ON_THE_LOOSE,
        vec![],
        Payment::from_pool(),
    ));
    let spirits = tokens_named(&s, P0, "Spirit Token");
    assert_eq!(spirits.len(), 2);
    assert!(
        spirits
            .iter()
            .all(|t| counters(&s, *t) == 0 && s.power(*t) == Some(2))
    );
    let c = s.characteristics(spirits[0]).unwrap();
    assert_eq!(c.colors, vec![Color::Red, Color::White]);

    // Flashback {4}{W}{W}: from the graveyard, so each Spirit you control
    // (the earlier ones too) gets a counter; the Bear doesn't.
    let s = Scenario::new().mana(P0, ManaType::White, 6).add_to(&s);
    let s = resolve_top(&cast_flashback(&s, P0, &ANTIQUITIES_ON_THE_LOOSE, vec![]));
    let spirits = tokens_named(&s, P0, "Spirit Token");
    assert_eq!(spirits.len(), 4);
    assert!(spirits.iter().all(|t| counters(&s, *t) == 1));
    assert_eq!(counters(&s, bf(&s, P0, &BEAR_CUB)), 0);
    exiled(&s, &ANTIQUITIES_ON_THE_LOOSE);
}

#[test]
fn ascendant_dustspeaker() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .graveyard(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[ASCENDANT_DUSTSPEAKER])
        .mana(P0, ManaType::White, 5)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &ASCENDANT_DUSTSPEAKER,
        vec![],
        Payment::from_pool(),
    ));
    let orc = bf(&s, P0, &ASCENDANT_DUSTSPEAKER);
    assert!(s.has_keyword(orc, Keyword::Flying));
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    assert!(rejects_targets(&s, vec![Target::Object(orc)]), "another");
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert_eq!(counters(&s, bear), 1);

    // At the beginning of combat on your turn: exile up to one target card
    // from a graveyard (any graveyard).
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    assert_eq!(s.turn.step, Step::BeginningOfCombat);
    let lions = s.find_in_graveyard(P1, &SAVANNAH_LIONS).unwrap();
    let exiling = resolve_top(&choose_targets(&s, P0, vec![Target::Object(lions)]));
    exiled(&exiling, &SAVANNAH_LIONS);
    let none = choose_targets(&s, P0, vec![]);
    assert!(none.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
}

#[test]
fn daydream() {
    // Exile, return with a +1/+1 counter, untapped (a new object, 400.7).
    let s = Scenario::new()
        .battlefield_tapped(P0, &[BEAR_CUB])
        .hand(P0, &[DAYDREAM])
        .mana(P0, ManaType::White, 1)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &DAYDREAM,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let new_bear = bf(&s, P0, &BEAR_CUB);
    assert_ne!(new_bear, bear);
    assert_eq!(counters(&s, new_bear), 1);
    assert!(!s.object(new_bear).unwrap().tapped);
    // Flashback {2}{W}: the old counter doesn't follow it.
    let s = Scenario::new().mana(P0, ManaType::White, 3).add_to(&s);
    let s = resolve_top(&cast_flashback(
        &s,
        P0,
        &DAYDREAM,
        vec![Target::Object(new_bear)],
    ));
    assert_eq!(counters(&s, bf(&s, P0, &BEAR_CUB)), 1);
    exiled(&s, &DAYDREAM);
}

#[test]
fn dig_site_inventory() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[DIG_SITE_INVENTORY])
        .mana(P0, ManaType::White, 2)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &DIG_SITE_INVENTORY,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(counters(&s, bear), 1);
    assert!(s.has_keyword(bear, Keyword::Vigilance));
    let s = resolve_top(&cast_flashback(
        &s,
        P0,
        &DIG_SITE_INVENTORY,
        vec![Target::Object(bear)],
    ));
    assert_eq!(counters(&s, bear), 2);
    exiled(&s, &DIG_SITE_INVENTORY);
}

#[test]
fn elite_interceptor() {
    // Enters prepared; Rejoinder may tap or untap target creature, then
    // you draw a card either way.
    let s = Scenario::new()
        .battlefield_tapped(P1, &[SERRA_ANGEL])
        .hand(P0, &[ELITE_INTERCEPTOR_REJOINDER])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ELITE_INTERCEPTOR_REJOINDER,
        vec![],
        Payment::from_pool(),
    ));
    let wizard = bf(&s, P0, &ELITE_INTERCEPTOR_REJOINDER);
    assert!(is_prepared(&s, wizard));
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(
        &cast_prepared(
            &s,
            P0,
            wizard,
            vec![Target::Object(angel)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(!is_prepared(&s, wizard));
    let hand = s.player(P0).hand.len();
    // Yes, then untap (the second option).
    let untapped = option(&option(&s, P0, 1), P0, 1);
    assert!(!untapped.object(angel).unwrap().tapped);
    assert_eq!(untapped.player(P0).hand.len(), hand + 1);
    // Decline: it stays tapped; the draw happens anyway.
    let declined = option(&s, P0, 0);
    assert!(declined.object(angel).unwrap().tapped);
    assert_eq!(declined.player(P0).hand.len(), hand + 1);
}

#[test]
fn emeritus_of_truce() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .hand(P0, &[EMERITUS_OF_TRUCE_SWORDS_TO_PLOWSHARES])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &EMERITUS_OF_TRUCE_SWORDS_TO_PLOWSHARES,
        vec![],
        Payment::from_pool(),
    ));
    let cat = bf(&s, P0, &EMERITUS_OF_TRUCE_SWORDS_TO_PLOWSHARES);
    // You get the Inkling: two creatures each, not more: not prepared.
    let mine = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P0)]));
    assert_eq!(tokens_named(&mine, P0, "Inkling Token").len(), 1);
    assert!(!is_prepared(&mine, cat));
    // The opponent gets it: three against one: prepared.
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(tokens_named(&s, P1, "Inkling Token").len(), 1);
    assert!(is_prepared(&s, cat));

    // Swords to Plowshares: its controller gains life equal to its power.
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(
        &cast_prepared(
            &s,
            P0,
            cat,
            vec![Target::Object(angel)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    exiled(&s, &SERRA_ANGEL);
    assert_eq!(s.player(P1).life, 24);
    assert_eq!(s.player(P0).life, 20);
}

#[test]
fn ennis_debate_moderator() {
    // Exile another creature you control; it returns at the next end step,
    // and a card was put into exile this turn: a counter on Ennis.
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[ENNIS_DEBATE_MODERATOR])
        .mana(P0, ManaType::White, 2)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &ENNIS_DEBATE_MODERATOR,
        vec![],
        Payment::from_pool(),
    ));
    let ennis = bf(&s, P0, &ENNIS_DEBATE_MODERATOR);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    exiled(&s, &BEAR_CUB);
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.stack.len() == 2);
    let s = resolve_all(&s);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert_eq!(counters(&s, ennis), 1);

    // Up to one: nothing exiled, no trigger.
    let s = Scenario::new()
        .hand(P0, &[ENNIS_DEBATE_MODERATOR])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ENNIS_DEBATE_MODERATOR,
        vec![],
        Payment::from_pool(),
    ));
    let ennis = bf(&s, P0, &ENNIS_DEBATE_MODERATOR);
    // No other creature: it goes on the stack with no target.
    assert!(s.pending.is_none());
    let s = resolve_top(&s);
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    // Only the (empty) delayed return triggers.
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(s.stack.is_empty());
    assert_eq!(counters(&s, ennis), 0);

    // A token put into exile isn't a card (rule 108.2).
    let token = CardDefinition::creature_token("Test Token", &[], &["Spirit"], 1, 1);
    let s = Scenario::new()
        .permanent(P0, token)
        .hand(P0, &[ENNIS_DEBATE_MODERATOR])
        .mana(P0, ManaType::White, 2)
        .build();
    let token = s.find_on_battlefield_named(P0, "Test Token").unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ENNIS_DEBATE_MODERATOR,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(token)]));
    assert!(s.find_on_battlefield_named(P0, "Test Token").is_none());
    let ennis = bf(&s, P0, &ENNIS_DEBATE_MODERATOR);
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!(s.stack.len(), 1, "only the delayed return");
    let s = resolve_top(&s);
    assert!(s.stack.is_empty());
    assert_eq!(counters(&s, ennis), 0, "no card was put into exile");
}

#[test]
fn erode() {
    let base = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .library(P1, &[FOREST, PLAINS])
        .hand(P0, &[ERODE])
        .mana(P0, ManaType::White, 1);
    let s = base.clone().build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast(
        &s,
        P0,
        &ERODE,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    // Its controller decides whether to search.
    assert_eq!(chooser(&s), P1);
    let declined = option(&s, P1, 0);
    assert!(declined.pending.is_none());
    assert_eq!(declined.player(P1).library.len(), 2);
    let s = option(&s, P1, 1);
    let plains = s
        .player(P1)
        .library
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Plains")
        .unwrap();
    let s = choose(&s, P1, vec![plains]);
    let land = bf(&s, P1, &PLAINS);
    assert!(s.object(land).unwrap().tapped);
    assert_eq!(s.player(P1).library.len(), 1);

    // A planeswalker is a legal target too.
    let s = base.battlefield(P1, &[AJANI_CALLER_OF_THE_PRIDE]).build();
    let ajani = bf(&s, P1, &AJANI_CALLER_OF_THE_PRIDE);
    let s = resolve_top(&cast(
        &s,
        P0,
        &ERODE,
        vec![Target::Object(ajani)],
        Payment::from_pool(),
    ));
    assert!(
        s.find_on_battlefield(P1, &AJANI_CALLER_OF_THE_PRIDE)
            .is_none()
    );
}

#[test]
fn graduation_day() {
    // Repartee: a counter on target creature you control.
    let s = Scenario::new()
        .battlefield(P0, &[GRADUATION_DAY, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[INTERJECTION])
        .mana(P0, ManaType::White, 1)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = cast(
        &s,
        P0,
        &INTERJECTION,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    );
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    assert!(rejects_targets(&s, vec![Target::Object(angel)]), "yours");
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert_eq!(counters(&s, bear), 1);
}

#[test]
fn group_project() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS, SERRA_ANGEL])
        .hand(P0, &[GROUP_PROJECT])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &GROUP_PROJECT, vec![], Payment::from_pool()));
    assert_eq!(tokens_named(&s, P0, "Spirit Token").len(), 1);
    // Flashback: tap three untapped creatures you control, no mana.
    let tappers = vec![
        bf(&s, P0, &BEAR_CUB),
        bf(&s, P0, &SAVANNAH_LIONS),
        bf(&s, P0, &SERRA_ANGEL),
    ];
    let card = s.find_in_graveyard(P0, &GROUP_PROJECT).unwrap();
    let tapping = |ids: &[ObjectId]| Payment {
        alternative: Some(AlternativeCost::Flashback),
        additional: vec![AdditionalCost::Tap(ids.to_vec())],
        ..Payment::default()
    };
    assert!(
        cast_from(&s, P0, card, vec![], tapping(&tappers[..2])).is_err(),
        "three, not two"
    );
    let s = resolve_top(&cast_from(&s, P0, card, vec![], tapping(&tappers)).unwrap());
    assert_eq!(tokens_named(&s, P0, "Spirit Token").len(), 2);
    assert!(tappers.iter().all(|t| s.object(*t).unwrap().tapped));
    exiled(&s, &GROUP_PROJECT);
}

#[test]
fn harsh_annotation() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[HARSH_ANNOTATION])
        .mana(P0, ManaType::White, 2)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast(
        &s,
        P0,
        &HARSH_ANNOTATION,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert_eq!(tokens_named(&s, P1, "Inkling Token").len(), 1);
    assert!(tokens_named(&s, P0, "Inkling Token").is_empty());
}

#[test]
fn honorbound_page() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[HONORBOUND_PAGE_FORUMS_FAVOR])
        .mana(P0, ManaType::White, 5)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &HONORBOUND_PAGE_FORUMS_FAVOR,
        vec![],
        Payment::from_pool(),
    ));
    let cat = bf(&s, P0, &HONORBOUND_PAGE_FORUMS_FAVOR);
    assert!(s.has_keyword(cat, Keyword::FirstStrike));
    assert!(is_prepared(&s, cat));
    // Forum's Favor: +1/+0 and flying.
    let s = resolve_top(
        &cast_prepared(
            &s,
            P0,
            cat,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(2)));
    assert!(s.has_keyword(bear, Keyword::Flying));
}

#[test]
fn informed_inkwright() {
    // Repartee: an Inkling; a spell targeting only a player doesn't count.
    let s = Scenario::new()
        .battlefield(P0, &[INFORMED_INKWRIGHT, BEAR_CUB])
        .hand(P0, &[INTERJECTION, LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let wizard = bf(&s, P0, &INFORMED_INKWRIGHT);
    assert!(s.has_keyword(wizard, Keyword::Vigilance));
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1, "no trigger");
    let s = resolve_top(&s);
    let s = cast(
        &s,
        P0,
        &INTERJECTION,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert_eq!(tokens_named(&s, P0, "Inkling Token").len(), 1);
}

#[test]
fn inkshape_demonstrator() {
    // Repartee: +1/+0 and lifelink until end of turn.
    let s = Scenario::new()
        .battlefield(P0, &[INKSHAPE_DEMONSTRATOR, BEAR_CUB])
        .hand(P0, &[INTERJECTION])
        .mana(P0, ManaType::White, 1)
        .build();
    let elephant = bf(&s, P0, &INKSHAPE_DEMONSTRATOR);
    let bear = bf(&s, P0, &BEAR_CUB);
    assert!(!s.has_keyword(elephant, Keyword::Lifelink));
    let s = resolve_top(&cast(
        &s,
        P0,
        &INTERJECTION,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(
        (s.power(elephant), s.toughness(elephant)),
        (Some(4), Some(4))
    );
    assert!(s.has_keyword(elephant, Keyword::Lifelink));

    // Ward {2}: an opponent's spell targeting it triggers ward.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[INKSHAPE_DEMONSTRATOR])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let elephant = bf(&s, P0, &INKSHAPE_DEMONSTRATOR);
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(elephant)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "ward triggers");
}

#[test]
fn interjection() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[INTERJECTION])
        .mana(P0, ManaType::White, 1)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &INTERJECTION,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(4)));
    assert!(s.has_keyword(bear, Keyword::FirstStrike));
}

#[test]
fn practiced_offense() {
    // A counter on each creature target player controls; target creature
    // gains double strike or lifelink, your choice.
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[PRACTICED_OFFENSE])
        .mana(P0, ManaType::White, 3)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast(
        &s,
        P0,
        &PRACTICED_OFFENSE,
        vec![Target::Player(P0), Target::Object(bear)],
        Payment::from_pool(),
    ));
    let all = |s: &GameState| (counters(s, bear), counters(s, lions), counters(s, angel));
    assert_eq!(all(&s), (1, 1, 0));
    let double = option(&s, P0, 0);
    assert!(double.has_keyword(bear, Keyword::DoubleStrike));
    assert!(!double.has_keyword(bear, Keyword::Lifelink));
    let s = option(&s, P0, 1);
    assert!(s.has_keyword(bear, Keyword::Lifelink));
    assert!(!s.has_keyword(bear, Keyword::DoubleStrike));

    // Flashback {1}{W}, targeting the opponent: their creatures.
    let s = Scenario::new().mana(P0, ManaType::White, 2).add_to(&s);
    let s = resolve_top(&cast_flashback(
        &s,
        P0,
        &PRACTICED_OFFENSE,
        vec![Target::Player(P1), Target::Object(lions)],
    ));
    let s = option(&s, P0, 0);
    assert_eq!(all(&s), (1, 1, 1));
    assert!(s.has_keyword(lions, Keyword::DoubleStrike));
    exiled(&s, &PRACTICED_OFFENSE);
}

#[test]
fn primary_research() {
    let s = Scenario::new()
        .graveyard(P0, &[BEAR_CUB, SERRA_ANGEL])
        .hand(P0, &[PRIMARY_RESEARCH])
        .library(P0, &[FOREST, FOREST, FOREST])
        .mana(P0, ManaType::White, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PRIMARY_RESEARCH,
        vec![],
        Payment::from_pool(),
    ));
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    assert!(
        rejects_targets(&s, vec![Target::Object(angel)]),
        "mana value 3 or less"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());

    // A card left your graveyard this turn (the Bear Cub it returned): draw
    // at your end step.
    assert!(s.player(P0).hand.is_empty());
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);

    // None left it: no trigger.
    let s = Scenario::new()
        .battlefield(P0, &[PRIMARY_RESEARCH])
        .library(P0, &[FOREST])
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert!(s.stack.is_empty());
}

#[test]
fn quill_blade_laureate() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[QUILL_BLADE_LAUREATE_TWOFOLD_INTENT])
        .mana(P0, ManaType::White, 4)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &QUILL_BLADE_LAUREATE_TWOFOLD_INTENT,
        vec![],
        Payment::from_pool(),
    ));
    let human = bf(&s, P0, &QUILL_BLADE_LAUREATE_TWOFOLD_INTENT);
    assert!(s.has_keyword(human, Keyword::DoubleStrike));
    assert!(is_prepared(&s, human));
    // Twofold Intent: +1/+0 and double strike.
    let s = resolve_top(
        &cast_prepared(
            &s,
            P0,
            human,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(2)));
    assert!(s.has_keyword(bear, Keyword::DoubleStrike));
}

#[test]
fn rapier_wit() {
    let stun = CounterKind::Named("stun".to_string());
    // Your turn: tapped and stunned; draw a card.
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[RAPIER_WIT])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::White, 2)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast(
        &s,
        P0,
        &RAPIER_WIT,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.object(angel).unwrap().tapped);
    assert_eq!(s.object(angel).unwrap().counter(&stun), 1);
    assert_eq!(s.player(P0).hand.len(), 1);

    // The opponent's turn: tapped, no stun counter.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[RAPIER_WIT])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::White, 2)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RAPIER_WIT,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.object(angel).unwrap().tapped);
    assert_eq!(s.object(angel).unwrap().counter(&stun), 0);
    assert_eq!(s.player(P0).hand.len(), 1);
}

#[test]
fn rehearsed_debater() {
    let s = Scenario::new()
        .battlefield(P0, &[REHEARSED_DEBATER, BEAR_CUB])
        .hand(P0, &[INTERJECTION])
        .mana(P0, ManaType::White, 1)
        .build();
    let djinn = bf(&s, P0, &REHEARSED_DEBATER);
    let bear = bf(&s, P0, &BEAR_CUB);
    assert!(s.has_keyword(djinn, Keyword::Vigilance));
    let s = resolve_top(&cast(
        &s,
        P0,
        &INTERJECTION,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(djinn), s.toughness(djinn)), (Some(4), Some(4)));
}

#[test]
fn restoration_seminar() {
    // Any nonland permanent card, whatever its mana value; then Paradigm
    // exiles it.
    let s = Scenario::new()
        .graveyard(P0, &[SERRA_ANGEL, FOREST])
        .hand(P0, &[RESTORATION_SEMINAR])
        .mana(P0, ManaType::White, 7)
        .build();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &RESTORATION_SEMINAR,
            vec![Target::Object(forest)],
            Payment::from_pool()
        )
        .is_err(),
        "nonland"
    );
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RESTORATION_SEMINAR,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    exiled(&s, &RESTORATION_SEMINAR);
}

#[test]
fn shattered_acolyte() {
    let s = Scenario::new()
        .battlefield(P0, &[SHATTERED_ACOLYTE])
        .battlefield(P1, &[DIARY_OF_DREAMS, BEAR_CUB])
        .mana(P0, ManaType::White, 1)
        .build();
    let dwarf = bf(&s, P0, &SHATTERED_ACOLYTE);
    assert!(s.has_keyword(dwarf, Keyword::Lifelink));
    let bear = bf(&s, P1, &BEAR_CUB);
    assert!(
        activate(
            &s,
            P0,
            dwarf,
            1,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err(),
        "artifact or enchantment"
    );
    let diary = bf(&s, P1, &DIARY_OF_DREAMS);
    let s = resolve_top(
        &activate(
            &s,
            P0,
            dwarf,
            1,
            vec![Target::Object(diary)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P0, &SHATTERED_ACOLYTE).is_some());
    assert!(s.find_in_graveyard(P1, &DIARY_OF_DREAMS).is_some());
}

#[test]
fn stand_up_for_yourself() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .hand(P0, &[STAND_UP_FOR_YOURSELF])
        .mana(P0, ManaType::White, 3)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    assert!(
        try_cast(
            &s,
            P0,
            &STAND_UP_FOR_YOURSELF,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err(),
        "power 2"
    );
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast(
        &s,
        P0,
        &STAND_UP_FOR_YOURSELF,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

#[test]
fn stirring_hopesinger() {
    let s = Scenario::new()
        .battlefield(P0, &[STIRRING_HOPESINGER, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[INTERJECTION])
        .mana(P0, ManaType::White, 1)
        .build();
    let bird = bf(&s, P0, &STIRRING_HOPESINGER);
    let bear = bf(&s, P0, &BEAR_CUB);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    assert!(s.has_keyword(bird, Keyword::Flying) && s.has_keyword(bird, Keyword::Lifelink));
    let s = resolve_top(&cast(
        &s,
        P0,
        &INTERJECTION,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert_eq!(
        (counters(&s, bird), counters(&s, bear), counters(&s, angel)),
        (1, 1, 0)
    );
}

#[test]
fn stone_docent() {
    let s = Scenario::new()
        .graveyard(P0, &[STONE_DOCENT])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::White, 1)
        .build();
    let docent = s.find_in_graveyard(P0, &STONE_DOCENT).unwrap();
    let s = resolve_top(&activate(&s, P0, docent, 0, vec![], Payment::from_pool()).unwrap());
    exiled(&s, &STONE_DOCENT);
    assert_eq!(s.player(P0).life, 22);
    let s = keep_all(&s);
    assert_eq!(s.player(P0).library.len(), 1);

    // Only as a sorcery.
    let s = Scenario::new()
        .active_player(P1)
        .graveyard(P0, &[STONE_DOCENT])
        .mana(P0, ManaType::White, 1)
        .build();
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let docent = s.find_in_graveyard(P0, &STONE_DOCENT).unwrap();
    assert!(activate(&s, P0, docent, 0, vec![], Payment::from_pool()).is_err());
}

#[test]
fn summoned_dromedary() {
    let s = Scenario::new()
        .graveyard(P0, &[SUMMONED_DROMEDARY])
        .mana(P0, ManaType::White, 2)
        .build();
    let camel = s.find_in_graveyard(P0, &SUMMONED_DROMEDARY).unwrap();
    let s = resolve_top(&activate(&s, P0, camel, 1, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &SUMMONED_DROMEDARY).is_some());
    let s = Scenario::new().mana(P0, ManaType::White, 4).add_to(&s);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SUMMONED_DROMEDARY,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.has_keyword(bf(&s, P0, &SUMMONED_DROMEDARY), Keyword::Vigilance));
}
