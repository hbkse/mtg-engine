//! Behaviour tests for the colorless Secrets of Strixhaven (SOS) cards:
//! each test casts, activates, triggers or attacks with the card and checks
//! the result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

#[test]
fn rancorous_archaic() {
    // Converge: white, blue and black (and colorless) mana: three counters.
    let s = Scenario::new()
        .hand(P0, &[RANCOROUS_ARCHAIC])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RANCOROUS_ARCHAIC,
        vec![],
        Payment::from_pool(),
    ));
    let archaic = bf(&s, P0, &RANCOROUS_ARCHAIC);
    assert_eq!(
        s.object(archaic)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        3
    );
    assert_eq!(s.power(archaic), Some(5));
}

#[test]
fn together_as_one() {
    // Converge: two colors: draw 2, 2 damage, gain 2.
    let s = Scenario::new()
        .hand(P0, &[TOGETHER_AS_ONE])
        .library(P1, &[FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = cast(
        &s,
        P0,
        &TOGETHER_AS_ONE,
        vec![Target::Player(P1), Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).hand.len(), 2);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 22);
}

#[test]
fn page_loose_leaf() {
    // Grandeur: discard another Page; reveal until an instant or sorcery.
    let s = Scenario::new()
        .battlefield(P0, &[PAGE_LOOSE_LEAF])
        .hand(P0, &[PAGE_LOOSE_LEAF])
        .library(P0, &[FOREST, SAVANNAH_LIONS, QUICK_STUDY, FOREST])
        .build();
    let page = bf(&s, P0, &PAGE_LOOSE_LEAF);
    let other = s.find_in_hand(P0, &PAGE_LOOSE_LEAF).unwrap();
    let s = activate(
        &s,
        P0,
        page,
        1,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Discard(other)],
            ..Payment::default()
        },
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &QUICK_STUDY).is_some());
    assert!(s.find_in_graveyard(P0, &PAGE_LOOSE_LEAF).is_some());
    assert_eq!(s.player(P0).library.len(), 3, "the rest on the bottom");
    let top = s.object(s.player(P0).library[0]).unwrap();
    assert_eq!(top.card.name, "Forest", "the unrevealed card stays on top");
}

#[test]
fn diary_of_dreams() {
    // A page counter per instant or sorcery; each makes the draw {1} cheaper.
    let s = Scenario::new()
        .battlefield(P0, &[DIARY_OF_DREAMS])
        .hand(P0, &[QUICK_STUDY, QUICK_STUDY])
        .library(P0, &[FOREST; 8])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let diary = bf(&s, P0, &DIARY_OF_DREAMS);
    let mut s = s;
    for _ in 0..2 {
        s = cast(&s, P0, &QUICK_STUDY, vec![], Payment::from_pool());
        while !s.stack.is_empty() {
            s = resolve_top(&s);
        }
    }
    let page = CounterKind::Named("page".to_string());
    assert_eq!(s.object(diary).unwrap().counter(&page), 2);
    // {5} less two: {3}.
    let s = Scenario::new().mana(P0, ManaType::Colorless, 3).add_to(&s);
    let hand = s.player(P0).hand.len();
    let s = activate(&s, P0, diary, 1, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), hand + 1);
}

#[test]
fn biblioplex_tomekeeper() {
    // Choose up to one: none (the ability is removed), or prepare a creature.
    let s = Scenario::new()
        .hand(P0, &[BIBLIOPLEX_TOMEKEEPER])
        .battlefield(P0, &[SPIRITCALL_ENTHUSIAST_SCROLLBOOST])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let cat = bf(&s, P0, &SPIRITCALL_ENTHUSIAST_SCROLLBOOST);
    let s = resolve_top(&cast(
        &s,
        P0,
        &BIBLIOPLEX_TOMEKEEPER,
        vec![],
        Payment::from_pool(),
    ));
    let none = match &s.pending {
        Some(Decision::TriggerMode {
            choose_none: Some(n),
            ..
        }) => *n,
        other => panic!("expected a mode choice with none allowed, got {other:?}"),
    };
    let declined = option(&s, P0, none);
    assert!(declined.stack.is_empty(), "removed");
    let s = option(&s, P0, 0);
    let s = choose_targets(&s, P0, vec![Target::Object(cat)]);
    let s = resolve_top(&s);
    assert!(is_prepared(&s, cat));
}

#[test]
fn the_dawning_archaic() {
    // {1} less for each instant and sorcery card in your graveyard: three.
    let s = Scenario::new()
        .hand(P0, &[THE_DAWNING_ARCHAIC])
        .graveyard(
            P0,
            &[
                QUICK_STUDY,
                MUSES_ENCOURAGEMENT,
                DECORUM_DISSERTATION,
                FOREST,
            ],
        )
        .library(P0, &[FOREST, FOREST, FOREST])
        .library(P1, &[FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Colorless, 7)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &THE_DAWNING_ARCHAIC,
        vec![],
        Payment::from_pool(),
    ));
    let archaic = bf(&s, P0, &THE_DAWNING_ARCHAIC);

    // Attacking: cast Quick Study from the graveyard for free; it's exiled
    // instead of going back.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0
            && s.turn.number > 1
            && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let study = s.find_in_graveyard(P0, &QUICK_STUDY).unwrap();
    let s = attack(&s, P0, &[archaic], P1);
    let s = choose_targets(&s, P0, vec![Target::Object(study)]);
    let s = resolve_top(&s);
    let card = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastIfAble { card, .. },
            ..
        }) => *card,
        other => panic!("expected the cast, got {other:?}"),
    };
    let s = cast_from(
        &s,
        P0,
        card,
        vec![],
        Payment {
            alternative: Some(AlternativeCost::WithoutPayingManaCost),
            ..Payment::default()
        },
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &QUICK_STUDY).is_none());
    exiled(&s, &QUICK_STUDY);
}

#[test]
fn sundering_archaic() {
    // Converge: three colors: a nonland permanent an opponent controls with
    // mana value 3 or less.
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB, FOREST])
        .battlefield(P0, &[SAVANNAH_LIONS])
        .hand(P0, &[SUNDERING_ARCHAIC])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SUNDERING_ARCHAIC,
        vec![],
        Payment::from_pool(),
    ));
    let rejects = |t: ObjectId| {
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(t)],
            },
            &ApplyFlags::NONE,
        )
        .is_err()
    };
    assert!(rejects(bf(&s, P1, &SERRA_ANGEL)), "mana value 5");
    assert!(rejects(bf(&s, P1, &FOREST)), "nonland");
    assert!(rejects(bf(&s, P0, &SAVANNAH_LIONS)), "an opponent's");
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    exiled(&s, &BEAR_CUB);

    // {2}: a card from any graveyard to the bottom of its owner's library.
    let s = Scenario::new()
        .graveyard(P1, &[SERRA_ANGEL])
        .library(P1, &[FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .add_to(&s);
    let archaic = bf(&s, P0, &SUNDERING_ARCHAIC);
    let angel = s.find_in_graveyard(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            archaic,
            1,
            vec![Target::Object(angel)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let bottom = *s.player(P1).library.last().unwrap();
    assert_eq!(s.object(bottom).unwrap().card.name, "Serra Angel");
    assert_eq!(s.player(P1).library.len(), 2);
}

#[test]
fn transcendent_archaic() {
    let base = |colors: &[ManaType]| {
        let mut sc = Scenario::new()
            .hand(P0, &[TRANSCENDENT_ARCHAIC, PLAINS])
            .library(P0, &[FOREST, FOREST, FOREST]);
        for c in colors {
            sc = sc.mana(P0, *c, 1);
        }
        sc.mana(P0, ManaType::Colorless, 7 - colors.len() as u32)
            .build()
    };
    let enter = |s: &GameState| {
        let s = resolve_top(&cast(
            s,
            P0,
            &TRANSCENDENT_ARCHAIC,
            vec![],
            Payment::from_pool(),
        ));
        resolve_top(&s)
    };
    // Two colors: draw two, then discard two.
    let s = enter(&base(&[ManaType::White, ManaType::Blue]));
    assert!(s.has_keyword(bf(&s, P0, &TRANSCENDENT_ARCHAIC), Keyword::Vigilance));
    let declined = option(&s, P0, 0);
    assert_eq!(declined.player(P0).hand.len(), 1);
    assert_eq!(declined.player(P0).library.len(), 3);
    let s = option(&s, P0, 1);
    assert_eq!(s.player(P0).hand.len(), 3);
    assert!(s.pending.is_some(), "discard two of three");
    let hand = s.player(P0).hand[..2].to_vec();
    let s = choose(&s, P0, hand);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).graveyard.len(), 2);

    // No colors: nothing drawn, so nothing discarded.
    let s = option(&enter(&base(&[])), P0, 1);
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.player(P0).graveyard.is_empty());
}

#[test]
fn mage_tower_referee() {
    // A multicolored spell: a counter; a monocolored one: nothing.
    let s = Scenario::new()
        .battlefield(P0, &[MAGE_TOWER_REFEREE])
        .hand(P0, &[SPIRIT_MASCOT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::White, 1)
        .build();
    let referee = bf(&s, P0, &MAGE_TOWER_REFEREE);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let s = cast(&s, P0, &SPIRIT_MASCOT, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert_eq!(
        s.object(referee)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
    assert_eq!(s.power(referee), Some(3));
}

#[test]
fn potioners_trove() {
    let s = Scenario::new()
        .battlefield(P0, &[POTIONERS_TROVE])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let trove = bf(&s, P0, &POTIONERS_TROVE);
    // {T}: one mana of any color.
    let s2 = activate_for_mana(&s, P0, trove, 0, Payment::default(), ManaType::Green).unwrap();
    assert_eq!(s2.player(P0).mana_pool.get(ManaType::Green), 1);
    // {T}: gain 2 life, only once you've cast an instant or sorcery.
    assert!(activate(&s, P0, trove, 1, vec![], Payment::default()).is_err());
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&activate(&s, P0, trove, 1, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).life, 22);
}

#[test]
fn strixhaven_skycoach() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[STRIXHAVEN_SKYCOACH])
        .library(P0, &[FOREST, PLAINS, SERRA_ANGEL])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &STRIXHAVEN_SKYCOACH,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    // You may search: decline, or find a basic land for your hand.
    let declined = option(&s, P0, 0);
    assert!(declined.player(P0).hand.is_empty());
    let s = option(&s, P0, 1);
    let plains = s
        .player(P0)
        .library
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Plains")
        .unwrap();
    let s = choose(&s, P0, vec![plains]);
    assert!(s.find_in_hand(P0, &PLAINS).is_some());
    assert_eq!(s.player(P0).library.len(), 2);

    // Crew 2: a 3/2 flier.
    let coach = bf(&s, P0, &STRIXHAVEN_SKYCOACH);
    assert_eq!(s.power(coach), None);
    let crew = s
        .abilities_of(coach)
        .iter()
        .position(|a| matches!(a, Ability::Activated(x) if x.text.as_deref() == Some("Crew 2")))
        .unwrap();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(
        &activate(
            &s,
            P0,
            coach,
            crew,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Tap(vec![bear])],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert_eq!((s.power(coach), s.toughness(coach)), (Some(3), Some(2)));
    assert!(s.has_keyword(coach, Keyword::Flying));
}
