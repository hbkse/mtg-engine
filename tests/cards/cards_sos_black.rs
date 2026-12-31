//! Behaviour tests for the black Secrets of Strixhaven (SOS) cards: each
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
fn decorum_dissertation() {
    // Paradigm: exiled as it resolves (the rest is in rules_keywords).
    let s = Scenario::new()
        .hand(P0, &[DECORUM_DISSERTATION])
        .library(P1, &[FOREST, FOREST])
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = cast(
        &s,
        P0,
        &DECORUM_DISSERTATION,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).hand.len(), 2);
    assert_eq!(s.player(P1).life, 18);
    exiled(&s, &DECORUM_DISSERTATION);
}

#[test]
fn foolish_fate() {
    let base = Scenario::new()
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[FOOLISH_FATE])
        .mana(P0, ManaType::Black, 3);
    // Without life gained this turn: just destroy.
    let s = base.clone().build();
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &FOOLISH_FATE,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
    assert_eq!(s.player(P1).life, 20);

    // Infusion: after gaining life, its controller loses 3.
    let s = base.hand(P0, &[SEND_IN_THE_PEST]).build();
    let s = gain_life_first(&s);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &FOOLISH_FATE,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 17);
}

/// P0 gains 1 life this turn (an ad hoc {0} sorcery).
fn gain_life_first(s: &GameState) -> GameState {
    let gain = CardDefinition::sorcery(OracleId::new("gain"), "Gain One", "{0}")
        .spell(vec![], Effect::gain_life(1));
    let s = Scenario::new().card_in_hand(P0, gain).add_to(s);
    let card = s.find_in_hand_named(P0, "Gain One").unwrap();
    resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap())
}

#[test]
fn lecturing_scornmage() {
    // Repartee: an instant targeting a creature; not one targeting a player.
    let s = Scenario::new()
        .battlefield(P0, &[LECTURING_SCORNMAGE])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[FOOLISH_FATE, DECORUM_DISSERTATION])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Black, 8)
        .build();
    let mage = bf(&s, P0, &LECTURING_SCORNMAGE);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let s = resolve_all(&cast(
        &s,
        P0,
        &FOOLISH_FATE,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    ));
    assert_eq!(
        s.object(mage)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
    let s = cast(
        &s,
        P0,
        &DECORUM_DISSERTATION,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1, "targets a player: no trigger");
}

#[test]
fn pull_from_the_grave() {
    let s = Scenario::new()
        .graveyard(P0, &[SAVANNAH_LIONS, BEAR_CUB])
        .hand(P0, &[PULL_FROM_THE_GRAVE])
        .mana(P0, ManaType::Black, 3)
        .build();
    let lions = s.find_in_graveyard(P0, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PULL_FROM_THE_GRAVE,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &SAVANNAH_LIONS).is_some());
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some(), "up to two");
    assert_eq!(s.player(P0).life, 22);
}

#[test]
fn send_in_the_pest() {
    let s = Scenario::new()
        .hand(P0, &[SEND_IN_THE_PEST])
        .hand(P1, &[FOREST])
        .library(P0, &[FOREST, FOREST])
        .library(P1, &[FOREST, FOREST])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SEND_IN_THE_PEST,
        vec![],
        Payment::from_pool(),
    ));
    // P1's only card is discarded.
    let s = if s.pending.is_some() {
        let card = s.player(P1).hand[0];
        choose(&s, P1, vec![card])
    } else {
        s
    };
    assert!(s.player(P1).hand.is_empty());
    let pests = tokens_named(&s, P0, "Pest Token");
    assert_eq!(pests.len(), 1);
    let pest = pests[0];

    // The Pest's attack trigger gains 1 life.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0
            && s.turn.number > 1
            && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[pest], P1);
    let s = resolve_all(&s);
    assert_eq!(s.player(P0).life, 21);
}

#[test]
fn ulna_alley_shopkeep() {
    let s = Scenario::new()
        .battlefield(P0, &[ULNA_ALLEY_SHOPKEEP])
        .build();
    let shop = bf(&s, P0, &ULNA_ALLEY_SHOPKEEP);
    assert_eq!(s.power(shop), Some(2));
    assert!(s.has_keyword(shop, Keyword::Menace));
    let s = gain_life_first(&s);
    assert_eq!(s.power(shop), Some(4));
}

#[test]
fn arcane_omens() {
    // Converge: black and green (and colorless): discard two.
    let s = Scenario::new()
        .hand(P0, &[ARCANE_OMENS])
        .hand(P1, &[FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ARCANE_OMENS,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let two: Vec<ObjectId> = s.player(P1).hand.iter().take(2).copied().collect();
    let s = choose(&s, P1, two);
    assert_eq!(s.player(P1).hand.len(), 1);
}

#[test]
fn pox_plague() {
    // Each player: half their life, half their hand, half their
    // permanents, rounded down.
    let s = Scenario::new()
        .hand(P0, &[POX_PLAGUE, FOREST, FOREST])
        .hand(P1, &[FOREST, FOREST, FOREST])
        .battlefield(P1, &[SAVANNAH_LIONS, BEAR_CUB, SERRA_ANGEL])
        .life(P1, 15)
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = resolve_top(&cast(&s, P0, &POX_PLAGUE, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).life, 10);
    assert_eq!(s.player(P1).life, 8);
    // P0 discards one of two; P1 one of three.
    let one = s.player(P0).hand[0];
    let s = choose(&s, P0, vec![one]);
    let one = s.player(P1).hand[0];
    let s = choose(&s, P1, vec![one]);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P1).hand.len(), 2);
    // P0 has no permanents; P1 sacrifices one of three.
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = choose(&s, P1, vec![angel]);
    assert_eq!(s.battlefield.len(), 2);
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

#[test]
fn ral_zarek_guest_lecturer() {
    // −1: any number of target players each discard a card.
    let s = Scenario::new()
        .battlefield(P0, &[RAL_ZAREK_GUEST_LECTURER])
        .hand(P0, &[FOREST])
        .hand(P1, &[FOREST])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .build();
    let ral = bf(&s, P0, &RAL_ZAREK_GUEST_LECTURER);
    let both = activate(
        &s,
        P0,
        ral,
        1,
        vec![Target::Player(P0), Target::Player(P1)],
        Payment::default(),
    )
    .unwrap();
    let both = resolve_top(&both);
    assert!(both.player(P0).hand.is_empty() && both.player(P1).hand.is_empty());

    // −7: P1 skips as many turns as coins came up heads.
    let s = Scenario::new()
        .battlefield(P0, &[RAL_ZAREK_GUEST_LECTURER])
        .counters(P0, &RAL_ZAREK_GUEST_LECTURER, CounterKind::Loyalty, 5)
        .library(P0, &[FOREST; 8])
        .library(P1, &[FOREST; 8])
        .seed(7)
        .build();
    let ral = bf(&s, P0, &RAL_ZAREK_GUEST_LECTURER);
    let s = activate(&s, P0, ral, 3, vec![Target::Player(P1)], Payment::default()).unwrap();
    let s = resolve_top(&s);
    let heads = s.player(P1).turns_to_skip;
    assert!(heads <= 5);
    let log_heads = s
        .log
        .iter()
        .map(|l| l.render())
        .any(|l| l == format!("5 coins flipped: {heads} heads"));
    assert!(log_heads);
    // P0 takes the next turns while P1 skips.
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert_eq!(s.turn.active_player, if heads > 0 { P0 } else { P1 });
}

/// Answers a pending choice of targets for a trigger, if there is one.
fn trigger_targets(s: &GameState, targets: Vec<Target>) -> GameState {
    match &s.pending {
        Some(Decision::TriggerTargets { player, .. }) => choose_targets(s, *player, targets),
        _ => s.clone(),
    }
}

/// P1 casts Last Gasp at `target`, which has "Ward—Discard a card": the
/// ward trigger resolves, and P1, with an empty hand, can't discard.
fn last_gasp_into_ward(s: &GameState, target: ObjectId) -> GameState {
    let s = cast(
        s,
        P1,
        &LAST_GASP,
        vec![Target::Object(target)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "ward triggers");
    resolve_top(&s)
}

/// A position where P1 is active and holds Last Gasp and the mana for it.
fn opponent_with_last_gasp(mine: &[OracleId]) -> GameState {
    Scenario::new()
        .active_player(P1)
        .battlefield(P0, mine)
        .hand(P1, &[LAST_GASP])
        .mana(P1, ManaType::Black, 2)
        .build()
}

#[test]
fn adventurous_eater() {
    // Enters prepared; Have a Bite: a +1/+1 counter and 1 life.
    let s = Scenario::new()
        .hand(P0, &[ADVENTUROUS_EATER_HAVE_A_BITE])
        .battlefield(P0, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ADVENTUROUS_EATER_HAVE_A_BITE,
        vec![],
        Payment::from_pool(),
    ));
    let eater = bf(&s, P0, &ADVENTUROUS_EATER_HAVE_A_BITE);
    assert!(is_prepared(&s, eater));
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let s = cast_prepared(
        &s,
        P0,
        eater,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    )
    .unwrap();
    assert!(!is_prepared(&s, eater));
    let s = resolve_top(&s);
    assert_eq!(
        s.object(lions)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
    assert_eq!(s.player(P0).life, 21);
}

#[test]
fn burrog_banemaker() {
    let s = Scenario::new()
        .battlefield(P0, &[BURROG_BANEMAKER])
        .mana(P0, ManaType::Black, 2)
        .build();
    let frog = bf(&s, P0, &BURROG_BANEMAKER);
    assert!(s.has_keyword(frog, Keyword::Deathtouch));
    let s = activate(&s, P0, frog, 1, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    assert_eq!((s.power(frog), s.toughness(frog)), (Some(2), Some(2)));
}

#[test]
fn cheerful_osteomancer() {
    // Enters prepared; Raise Dead returns a creature card to hand.
    let s = Scenario::new()
        .hand(P0, &[CHEERFUL_OSTEOMANCER_RAISE_DEAD])
        .graveyard(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CHEERFUL_OSTEOMANCER_RAISE_DEAD,
        vec![],
        Payment::from_pool(),
    ));
    let orc = bf(&s, P0, &CHEERFUL_OSTEOMANCER_RAISE_DEAD);
    assert!(is_prepared(&s, orc));
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(
        &cast_prepared(
            &s,
            P0,
            orc,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
}

#[test]
fn cost_of_brilliance() {
    let base = Scenario::new()
        .hand(P0, &[COST_OF_BRILLIANCE])
        .battlefield(P0, &[SAVANNAH_LIONS])
        .library(P1, &[FOREST, FOREST])
        .mana(P0, ManaType::Black, 3)
        .build();
    // With a creature: the counter too.
    let lions = bf(&base, P0, &SAVANNAH_LIONS);
    let s = resolve_top(&cast(
        &base,
        P0,
        &COST_OF_BRILLIANCE,
        vec![Target::Player(P1), Target::Object(lions)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).hand.len(), 2);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.power(lions), Some(3));
    // Up to one: no creature.
    let s = resolve_top(&cast(
        &base,
        P0,
        &COST_OF_BRILLIANCE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).hand.len(), 2);
    assert_eq!(s.power(lions), Some(2));
}

#[test]
fn emeritus_of_woe() {
    // Enters prepared; Demonic Tutor finds any card.
    let s = Scenario::new()
        .hand(P0, &[EMERITUS_OF_WOE_DEMONIC_TUTOR])
        .library(P0, &[FOREST, SERRA_ANGEL, FOREST])
        .mana(P0, ManaType::Black, 6)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &EMERITUS_OF_WOE_DEMONIC_TUTOR,
        vec![],
        Payment::from_pool(),
    ));
    let woe = bf(&s, P0, &EMERITUS_OF_WOE_DEMONIC_TUTOR);
    assert!(is_prepared(&s, woe));
    let s = resolve_top(&cast_prepared(&s, P0, woe, vec![], Payment::from_pool()).unwrap());
    let angel = s
        .player(P0)
        .library
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(&SERRA_ANGEL))
        .unwrap();
    let s = choose(&s, P0, vec![angel]);
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());

    // End step: prepared again only if two or more creatures died.
    let at_end = |died: u32| {
        let s = Scenario::new()
            .battlefield(P0, &[EMERITUS_OF_WOE_DEMONIC_TUTOR])
            .creatures_died_this_turn(died)
            .build();
        let woe = bf(&s, P0, &EMERITUS_OF_WOE_DEMONIC_TUTOR);
        let s = advance_until(&s, |s| s.turn.step == Step::End);
        let s = if s.stack.is_empty() {
            s
        } else {
            resolve_top(&s)
        };
        is_prepared(&s, woe)
    };
    assert!(at_end(2));
    assert!(!at_end(1));
}

#[test]
fn end_of_the_hunt() {
    // The greatest mana value among creatures and planeswalkers.
    let s = Scenario::new()
        .hand(P0, &[END_OF_THE_HUNT, END_OF_THE_HUNT])
        .battlefield(P1, &[SAVANNAH_LIONS, SERRA_ANGEL])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &END_OF_THE_HUNT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    exiled(&s, &SERRA_ANGEL);
    let s = Scenario::new()
        .battlefield(P1, &[RAL_ZAREK_GUEST_LECTURER])
        .add_to(&s);
    let s = resolve_top(&cast(
        &s,
        P0,
        &END_OF_THE_HUNT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    exiled(&s, &RAL_ZAREK_GUEST_LECTURER);
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_some());
}

#[test]
fn eternal_student() {
    let s = Scenario::new()
        .graveyard(P0, &[ETERNAL_STUDENT])
        .mana(P0, ManaType::Black, 2)
        .build();
    let student = s.find_in_graveyard(P0, &ETERNAL_STUDENT).unwrap();
    let s = activate(&s, P0, student, 0, vec![], Payment::from_pool()).unwrap();
    exiled(&s, &ETERNAL_STUDENT);
    let s = resolve_top(&s);
    let inklings = tokens_named(&s, P0, "Inkling Token");
    assert_eq!(inklings.len(), 2);
    assert!(s.has_keyword(inklings[0], Keyword::Flying));
}

#[test]
fn forum_necroscribe() {
    // Repartee: a creature card from the graveyard to the battlefield.
    let s = Scenario::new()
        .battlefield(P0, &[FORUM_NECROSCRIBE])
        .battlefield(P1, &[SERRA_ANGEL])
        .graveyard(P0, &[BEAR_CUB])
        .hand(P0, &[LAST_GASP])
        .mana(P0, ManaType::Black, 2)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = cast(
        &s,
        P0,
        &LAST_GASP,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    );
    let s = trigger_targets(&s, vec![Target::Object(bear)]);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());

    // Ward—Discard a card: an opponent with no card to discard is countered.
    let s = opponent_with_last_gasp(&[FORUM_NECROSCRIBE]);
    let scribe = bf(&s, P0, &FORUM_NECROSCRIBE);
    let s = last_gasp_into_ward(&s, scribe);
    assert!(s.stack.is_empty(), "Last Gasp countered");
    assert_eq!(s.power(scribe), Some(5));
}

#[test]
fn grave_researcher() {
    // Upkeep: surveil 1, then prepared with three creature cards in the
    // graveyard.
    let upkeep = |to_graveyard: bool| {
        let s = Scenario::new()
            .active_player(P1)
            .step(Step::End)
            .battlefield(P0, &[GRAVE_RESEARCHER_REANIMATE])
            .graveyard(P0, &[BEAR_CUB, SAVANNAH_LIONS])
            .library(P0, &[SERRA_ANGEL, FOREST])
            .build();
        let researcher = bf(&s, P0, &GRAVE_RESEARCHER_REANIMATE);
        let s = advance_until(&s, |s| s.turn.active_player == P0 && !s.stack.is_empty());
        assert_eq!(s.turn.step, Step::Upkeep);
        let s = resolve_top(&s);
        let top = s.player(P0).library[0];
        let s = choose(&s, P0, if to_graveyard { vec![top] } else { vec![] });
        (s, researcher)
    };
    let (kept, researcher) = upkeep(false);
    assert!(!is_prepared(&kept, researcher));
    let (s, researcher) = upkeep(true);
    assert!(is_prepared(&s, researcher));

    // Reanimate: from any graveyard, losing life equal to its mana value.
    let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
    let s = Scenario::new()
        .graveyard(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Black, 1)
        .add_to(&s);
    let bear = s.find_in_graveyard(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(
        &cast_prepared(
            &s,
            P0,
            researcher,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert_eq!(s.player(P0).life, 18);
}

#[test]
fn leech_collector() {
    // The first life gained each turn prepares it; the second doesn't.
    let s = Scenario::new()
        .battlefield(P0, &[LEECH_COLLECTOR_BLOODLETTING])
        .mana(P0, ManaType::Black, 1)
        .build();
    let leech = bf(&s, P0, &LEECH_COLLECTOR_BLOODLETTING);
    let s = resolve_all(&gain_life_first(&s));
    assert!(is_prepared(&s, leech));
    // Bloodletting: each opponent loses 2.
    let s = resolve_top(&cast_prepared(&s, P0, leech, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P1).life, 18);
    assert!(!is_prepared(&s, leech));
    let s = gain_life_first(&s);
    assert!(s.stack.is_empty(), "not the first time this turn");
    assert!(!is_prepared(&s, leech));
}

#[test]
fn masterful_flourish() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS])
        .hand(P0, &[MASTERFUL_FLOURISH])
        .mana(P0, ManaType::Black, 1)
        .build();
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &MASTERFUL_FLOURISH,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(lions), Some(3));
    assert!(s.has_keyword(lions, Keyword::Indestructible));
}

#[test]
fn melancholic_poet() {
    let s = Scenario::new()
        .battlefield(P0, &[MELANCHOLIC_POET])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[LAST_GASP])
        .mana(P0, ManaType::Black, 2)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_all(&cast(
        &s,
        P0,
        &LAST_GASP,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 21);
}

#[test]
fn moseo_veins_new_dean() {
    // Enters: a Pest.
    let s = Scenario::new()
        .hand(P0, &[MOSEO_VEINS_NEW_DEAN])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_all(&cast(
        &s,
        P0,
        &MOSEO_VEINS_NEW_DEAN,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(tokens_named(&s, P0, "Pest Token").len(), 1);

    // Infusion: 1 life gained, so a creature card with mana value 1 or less.
    let base = Scenario::new()
        .battlefield(P0, &[MOSEO_VEINS_NEW_DEAN])
        .graveyard(P0, &[SAVANNAH_LIONS, BEAR_CUB]);
    let s = gain_life_first(&base.clone().build());
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let lions = s.find_in_graveyard(P0, &SAVANNAH_LIONS).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bear)],
            },
            &ApplyFlags::NONE,
        )
        .is_err(),
        "mana value 2 is more than 1"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(lions)]));
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());

    // No life gained: no trigger.
    let s = advance_until(&base.build(), |s| s.turn.step == Step::End);
    assert!(s.stack.is_empty() && s.pending.is_none());
}

#[test]
fn poisoners_apprentice() {
    let base = Scenario::new()
        .hand(P0, &[POISONERS_APPRENTICE])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 3);
    // No life gained: nothing.
    let s = base.clone().build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast(
        &s,
        P0,
        &POISONERS_APPRENTICE,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&trigger_targets(&s, vec![Target::Object(angel)]));
    assert_eq!(s.power(angel), Some(4));
    // Infusion: -4/-4.
    let s = gain_life_first(&base.build());
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast(
        &s,
        P0,
        &POISONERS_APPRENTICE,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&trigger_targets(&s, vec![Target::Object(angel)]));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

#[test]
fn postmortem_professor() {
    // Attacks: drain 1.
    let s = Scenario::new()
        .battlefield(P0, &[POSTMORTEM_PROFESSOR])
        .build();
    let prof = bf(&s, P0, &POSTMORTEM_PROFESSOR);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = resolve_all(&attack(&s, P0, &[prof], P1));
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 21);

    // Can't block.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[POSTMORTEM_PROFESSOR])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let prof = bf(&s, P0, &POSTMORTEM_PROFESSOR);
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P1, &[bear], P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P0,
                vec![BlockDeclaration {
                    blocker: prof,
                    attacker: bear,
                }]
            )
            .build(),
            &ApplyFlags::NONE,
        )
        .is_err()
    );

    // From the graveyard, exiling an instant or sorcery card.
    let s = Scenario::new()
        .graveyard(P0, &[POSTMORTEM_PROFESSOR, QUICK_STUDY])
        .mana(P0, ManaType::Black, 2)
        .build();
    let prof = s.find_in_graveyard(P0, &POSTMORTEM_PROFESSOR).unwrap();
    let study = s.find_in_graveyard(P0, &QUICK_STUDY).unwrap();
    let s = activate(
        &s,
        P0,
        prof,
        2,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Exile(study)],
            ..Payment::from_pool()
        },
    )
    .unwrap();
    exiled(&s, &QUICK_STUDY);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &POSTMORTEM_PROFESSOR).is_some());
}

#[test]
fn rabid_attack() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS, BEAR_CUB])
        .hand(P0, &[RABID_ATTACK, FOOLISH_FATE])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Black, 5)
        .build();
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &RABID_ATTACK,
        vec![Target::Object(lions), Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(lions), Some(3));
    assert_eq!(s.power(bear), Some(3));
    // It dies: draw a card (Foolish Fate left the hand, a card came in).
    let hand = s.player(P0).hand.len();
    let s = resolve_all(&resolve_top(&cast(
        &s,
        P0,
        &FOOLISH_FATE,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P0).hand.len(), hand);
}

#[test]
fn scathing_shadelock() {
    // Prepared at the beginning of the first main phase.
    let s = Scenario::new()
        .step(Step::Upkeep)
        .battlefield(P0, &[SCATHING_SHADELOCK_VENOMOUS_WORDS, SAVANNAH_LIONS])
        .library(P0, &[FOREST, FOREST])
        .build();
    let snake = bf(&s, P0, &SCATHING_SHADELOCK_VENOMOUS_WORDS);
    let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
    assert!(!s.stack.is_empty());
    let s = resolve_top(&s);
    assert!(is_prepared(&s, snake));
    // Venomous Words: +2/+0 and deathtouch.
    let s = Scenario::new().mana(P0, ManaType::Black, 1).add_to(&s);
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let s = resolve_top(
        &cast_prepared(
            &s,
            P0,
            snake,
            vec![Target::Object(lions)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.power(lions), Some(4));
    assert!(s.has_keyword(lions, Keyword::Deathtouch));
}

#[test]
fn scheming_silvertongue() {
    // Second main phase: prepared if 2 or more life was gained this turn.
    let base = Scenario::new()
        .battlefield(P0, &[SCHEMING_SILVERTONGUE_SIGN_IN_BLOOD])
        .library(P1, &[FOREST, FOREST])
        .build();
    let vamp = bf(&base, P0, &SCHEMING_SILVERTONGUE_SIGN_IN_BLOOD);
    assert!(base.has_keyword(vamp, Keyword::Lifelink));
    let second_main = |s: &GameState| {
        let s = advance_until(s, |s| s.turn.step == Step::PostcombatMain);
        if s.stack.is_empty() {
            s
        } else {
            resolve_top(&s)
        }
    };
    let one = second_main(&gain_life_first(&base));
    assert!(!is_prepared(&one, vamp), "only 1 life");
    let s = second_main(&gain_life_first(&gain_life_first(&base)));
    assert!(is_prepared(&s, vamp));
    // Sign in Blood.
    let s = Scenario::new().mana(P0, ManaType::Black, 2).add_to(&s);
    let s = resolve_top(
        &cast_prepared(&s, P0, vamp, vec![Target::Player(P1)], Payment::from_pool()).unwrap(),
    );
    assert_eq!(s.player(P1).hand.len(), 2);
    assert_eq!(s.player(P1).life, 18);
}

#[test]
fn sneering_shadewriter() {
    let s = Scenario::new()
        .hand(P0, &[SNEERING_SHADEWRITER])
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = resolve_all(&cast(
        &s,
        P0,
        &SNEERING_SHADEWRITER,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 22);
    let writer = bf(&s, P0, &SNEERING_SHADEWRITER);
    assert!(s.has_keyword(writer, Keyword::Flying));
}

#[test]
fn tragedy_feaster() {
    // End step without life gained: sacrifice a permanent.
    let base = Scenario::new().battlefield(P0, &[TRAGEDY_FEASTER, SAVANNAH_LIONS]);
    let s = advance_until(&base.clone().build(), |s| {
        s.turn.step == Step::End && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let s = choose(&s, P0, vec![lions]);
    assert!(s.find_in_graveyard(P0, &SAVANNAH_LIONS).is_some());
    assert!(s.find_on_battlefield(P0, &TRAGEDY_FEASTER).is_some());
    // With life gained: nothing.
    let s = gain_life_first(&base.build());
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    let s = if s.stack.is_empty() {
        s
    } else {
        resolve_top(&s)
    };
    assert!(s.pending.is_none());
    assert_eq!(s.battlefield.len(), 2);

    // Ward—Discard a card.
    let s = opponent_with_last_gasp(&[TRAGEDY_FEASTER]);
    let feaster = bf(&s, P0, &TRAGEDY_FEASTER);
    assert!(s.has_keyword(feaster, Keyword::Trample));
    let s = last_gasp_into_ward(&s, feaster);
    assert!(s.stack.is_empty(), "Last Gasp countered");
    assert_eq!(s.power(feaster), Some(7));
}

#[test]
fn wander_off() {
    let s = Scenario::new()
        .hand(P0, &[WANDER_OFF])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 4)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast(
        &s,
        P0,
        &WANDER_OFF,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    exiled(&s, &SERRA_ANGEL);
}

#[test]
fn withering_curse() {
    let base = Scenario::new()
        .hand(P0, &[WITHERING_CURSE])
        .battlefield(P1, &[SAVANNAH_LIONS, SERRA_ANGEL])
        .mana(P0, ManaType::Black, 3);
    // -2/-2: the 2/1 dies, the 4/4 is 2/2.
    let s = base.clone().build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast(
        &s,
        P0,
        &WITHERING_CURSE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
    assert_eq!(s.power(angel), Some(2));
    // Infusion: destroy all creatures instead.
    let s = gain_life_first(&base.build());
    let s = resolve_top(&cast(
        &s,
        P0,
        &WITHERING_CURSE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
}

#[test]
fn arnyn_deathbloom_botanist() {
    // Rule 603.10a: "with power or toughness 1 or less" is judged on the
    // creature as it last existed on the battlefield, counters included.
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                ARNYN_DEATHBLOOM_BOTANIST,
                HUNGRY_GHOUL,
                BEAR_CUB,
                SAVANNAH_LIONS,
                BURROG_BANEMAKER,
            ],
        )
        .counters(P0, &BURROG_BANEMAKER, CounterKind::PlusOnePlusOne, 1)
        .mana(P0, ManaType::Black, 3)
        .build();
    let ghoul = bf(&s, P0, &HUNGRY_GHOUL);
    let sacrifice = |s: &GameState, card: &OracleId| {
        let victim = bf(s, P0, card);
        let s = activate(
            s,
            P0,
            ghoul,
            0,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(victim)],
                ..Payment::from_pool()
            },
        )
        .unwrap();
        let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
            choose_targets(&s, P0, vec![Target::Player(P1)])
        } else {
            s
        };
        resolve_all(&s)
    };
    // A 2/2 dying: no trigger.
    let s = sacrifice(&s, &BEAR_CUB);
    assert_eq!(s.player(P1).life, 20);
    // A 1/1 with a +1/+1 counter (a 2/2 as it last existed): no trigger.
    let s = sacrifice(&s, &BURROG_BANEMAKER);
    assert_eq!(s.player(P1).life, 20);
    // A 2/1 (toughness 1): drains 2.
    let s = sacrifice(&s, &SAVANNAH_LIONS);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 22);
}

#[test]
fn dissection_practice() {
    let base = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[DISSECTION_PRACTICE])
        .mana(P0, ManaType::Black, 1)
        .build();
    let bear = bf(&base, P0, &BEAR_CUB);
    let lions = bf(&base, P1, &SAVANNAH_LIONS);
    // Both: +1/+1 on the Bear Cub, -1/-1 on the Lions (which die).
    let s = resolve_all(&cast(
        &base,
        P0,
        &DISSECTION_PRACTICE,
        vec![
            Target::Player(P1),
            Target::Object(bear),
            Target::Object(lions),
        ],
        Payment::from_pool(),
    ));
    assert_eq!((s.player(P1).life, s.player(P0).life), (19, 21));
    assert_eq!(s.power(bear), Some(3));
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
    // Rule 601.2c: no creature for the +1/+1, the Lions for the -1/-1.
    let s = resolve_all(&cast(
        &base,
        P0,
        &DISSECTION_PRACTICE,
        vec![Target::Player(P1), Target::Unchosen, Target::Object(lions)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bear), Some(2));
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
    // Just the drain.
    let s = resolve_all(&cast(
        &base,
        P0,
        &DISSECTION_PRACTICE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.power(bear), Some(2));
}

#[test]
fn grave_researcher_loses_life_for_the_card_in_the_graveyard() {
    // A Clone returned copies a 5-drop, but the card's mana value is 4.
    let s = Scenario::new()
        .battlefield(P0, &[GRAVE_RESEARCHER_REANIMATE])
        .battlefield(P1, &[SERRA_ANGEL])
        .graveyard(P0, &[CLONE])
        .mana(P0, ManaType::Black, 1)
        .prepared(P0, &GRAVE_RESEARCHER_REANIMATE)
        .build();
    let researcher = bf(&s, P0, &GRAVE_RESEARCHER_REANIMATE);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let clone = s.find_in_graveyard(P0, &CLONE).unwrap();
    let s = resolve_top(
        &cast_prepared(
            &s,
            P0,
            researcher,
            vec![Target::Object(clone)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = choose(&s, P0, vec![angel]);
    assert_eq!(s.find_all_on_battlefield(P0, &SERRA_ANGEL).len(), 1);
    assert_eq!(s.player(P0).life, 16);
}

/// Scheming Silvertongue: only the turn's second main phase, not a third
/// (rule 505.1b).
#[test]
fn scheming_silvertongue_ignores_a_third_main_phase() {
    let s = Scenario::new()
        .battlefield(P0, &[SCHEMING_SILVERTONGUE_SIGN_IN_BLOOD])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[RELENTLESS_ASSAULT])
        .build();
    let s = gain_life_first(&gain_life_first(&s));
    let s = resolve_top(&advance_until(&s, |s| s.turn.step == Step::PostcombatMain));
    let lands: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.is_land())
        .map(|o| o.id)
        .collect();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RELENTLESS_ASSAULT,
        vec![],
        Payment::tap(&lands),
    ));
    let s = advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert!(s.stack.is_empty());
}

/// Scheming Silvertongue: the third main phase of a turn isn't the second
/// (rule 505.1a).
#[test]
fn scheming_silvertongue_waits_for_no_third_main_phase() {
    let s = Scenario::new()
        .battlefield(P0, &[SCHEMING_SILVERTONGUE_SIGN_IN_BLOOD])
        .battlefield(P0, &[MOUNTAIN; 4])
        .hand(P0, &[SEIZE_THE_DAY])
        .build();
    let at_second_main = |s: &GameState| {
        advance_until(s, |s| {
            s.turn.step == Step::PostcombatMain && s.priority.is_some()
        })
    };
    let s = gain_life_first(&gain_life_first(&at_second_main(&s)));
    let vamp = vec![Target::Object(bf(
        &s,
        P0,
        &SCHEMING_SILVERTONGUE_SIGN_IN_BLOOD,
    ))];
    let pay = Payment::tap(&s.find_all_on_battlefield(P0, &MOUNTAIN));
    let s = resolve_top(&cast(&s, P0, &SEIZE_THE_DAY, vamp, pay));
    let s = at_second_main(&to_declare_attackers(&s));
    assert!(s.stack.is_empty(), "the third main phase");
}

/// Paradigm: "you may cast a copy of it from exile" copies the spell as it
/// was, even once its card has left exile (ruling).
#[test]
fn decorum_dissertation_is_copied_after_its_card_leaves_exile() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[DECORUM_DISSERTATION, PULL_FROM_ETERNITY])
        .unknown_library(P0, 12)
        .unknown_library(P1, 12)
        .build();
    let s = play(&s, P0, &DECORUM_DISSERTATION, vec![Target::Player(P0)]);
    let card = Target::Object(exiled(&s, &DECORUM_DISSERTATION));
    let s = play(&s, P0, &PULL_FROM_ETERNITY, vec![card]);
    assert!(s.find_in_graveyard(P0, &DECORUM_DISSERTATION).is_some());
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::EffectChoice { .. }))
    });
    let Some(Decision::EffectChoice {
        choice: EffectChoice::CastCopy { copy, .. },
        ..
    }) = &s.pending
    else {
        panic!("{:?}", s.pending)
    };
    let copy = s.object(*copy).unwrap();
    assert!(copy.is_copy && copy.zone == Zone::Exile);
    assert_eq!(
        (s.turn.active_player, s.turn.step),
        (P0, Step::PrecombatMain)
    );
}

/// Paradigm on a copy of the spell, which resolves first: the copy cast each
/// turn is of that copy (707.10), though it has no card.
#[test]
fn decorum_dissertation_copied_as_it_was_cast() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[DECORUM_DISSERTATION, REVERBERATE])
        .unknown_library(P0, 12)
        .unknown_library(P1, 12)
        .build();
    let on = vec![Target::Player(P0)];
    let s = cast(&s, P0, &DECORUM_DISSERTATION, on, Payment::from_pool());
    let spell = vec![Target::Object(spell_at(&s, 0))];
    let mut s = play(&s, P0, &REVERBERATE, spell);
    while !s.stack.is_empty() || s.pending.is_some() {
        s = match s.pending {
            Some(_) => choose_targets(&s, P0, vec![Target::Player(P0)]),
            None => resolve_top(&s),
        };
    }
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::EffectChoice { .. }))
    });
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastCopy { .. },
            ..
        })
    ));
}

/// Rule 723.3c: a prepared permanent that phases out has no copy of its
/// prepare spell in exile, and makes another as it phases in, still prepared.
#[test]
fn a_prepared_creature_that_phases_makes_another_copy() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[CHEERFUL_OSTEOMANCER_RAISE_DEAD])
        .prepared(P0, &CHEERFUL_OSTEOMANCER_RAISE_DEAD)
        .hand(P0, &[SLIP_OUT_THE_BACK])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let creature = bf(&s, P0, &CHEERFUL_OSTEOMANCER_RAISE_DEAD);
    let copy = prepared_copy(&s, creature);
    let s = play(&s, P0, &SLIP_OUT_THE_BACK, vec![Target::Object(creature)]);
    assert!(s.object(copy).is_none() && s.exile.is_empty());
    let s = to_next_turn(&to_next_turn(&s));
    assert!(is_prepared(&s, creature));
    assert_ne!(prepared_copy(&s, creature), copy);
}
