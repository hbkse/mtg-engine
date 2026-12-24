//! Behaviour tests for the multicolor Kaldheim Commander (KHC) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Elderfang Venom: "Attacking Elves you control have deathtouch."
#[test]
fn elderfang_venom_poisons_attacking_elves() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[ELDERFANG_VENOM, ELVISH_WARRIOR, LLANOWAR_ELVES, HILL_GIANT],
        )
        .build();
    let [warrior, elves, giant] =
        [ELVISH_WARRIOR, LLANOWAR_ELVES, HILL_GIANT].map(|c| bf(&s, P0, &c));
    let s = attack(&s, P0, &[warrior, giant], P1);
    assert!(s.has_keyword(warrior, Keyword::Deathtouch));
    assert!(!s.has_keyword(elves, Keyword::Deathtouch));
    assert!(!s.has_keyword(giant, Keyword::Deathtouch));
}

/// Elderfang Venom: "Whenever an Elf you control dies, each opponent loses 1
/// life and you gain 1 life."
#[test]
fn elderfang_venom_drains_as_your_elves_die() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[WRATH_OF_GOD])
        .battlefield(
            P0,
            &[ELDERFANG_VENOM, ELVISH_WARRIOR, LLANOWAR_ELVES, HILL_GIANT],
        )
        .battlefield(P1, &[ELVISH_ARCHERS])
        .build();
    let s = resolve_stack(&cast(&s, P0, &WRATH_OF_GOD, vec![], Payment::from_pool()));
    assert_eq!((s.player(P0).life, s.player(P1).life), (22, 18));
}

/// Ethereal Valkyrie, entered with `card` in hand, which is exiled.
fn valkyrie_foretells(card: &OracleId) -> GameState {
    let s = pool_for(Scenario::new(), P0, "{4}{W}{U}")
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[ETHEREAL_VALKYRIE, card.clone()])
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let s = resolve_top(&play(&s, P0, &ETHEREAL_VALKYRIE, vec![]));
    assert_eq!(s.player(P0).hand.len(), 2, "drew first");
    let id = s.find_in_hand(P0, card).unwrap();
    let s = choose(&s, P0, vec![id]);
    assert_eq!(s.player(P0).hand.len(), 1);
    s
}

fn foretell_payment(lands: &[ObjectId], instance: Option<usize>) -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Foretell),
        alternative_instance: instance,
        ..Payment::tap(lands)
    }
}

/// Ethereal Valkyrie: the card exiled is foretold, hidden from the opponent,
/// castable from the next turn on for its mana cost less {2}, even with the
/// Valkyrie gone.
#[test]
fn ethereal_valkyrie_foretells_a_card_from_your_hand() {
    let mut s = valkyrie_foretells(&HILL_GIANT);
    let giant = *s.exile.last().unwrap();
    assert!(s.visible_to(giant, P0) && !s.visible_to(giant, P1));
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let payment = foretell_payment(&mountains[..2], None);
    assert!(cast_from(&s, P0, giant, vec![], payment.clone()).is_err());
    let valkyrie = bf(&s, P0, &ETHEREAL_VALKYRIE);
    s.object_mut(valkyrie).unwrap().damage = 9;
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain
    });
    assert!(s.find_on_battlefield(P0, &ETHEREAL_VALKYRIE).is_none());
    // Hill Giant is {3}{R}.
    let short = foretell_payment(&mountains[..1], None);
    assert!(cast_from(&s, P0, giant, vec![], short).is_err());
    let s = resolve_top(&cast_from(&s, P0, giant, vec![], payment).unwrap());
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
}

/// Ethereal Valkyrie: a card with foretell of its own has both costs (its
/// ruling).
#[test]
fn ethereal_valkyrie_leaves_a_card_its_own_foretell_cost() {
    let s = valkyrie_foretells(&POISON_THE_CUP);
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain
    });
    let cup = *s.exile.last().unwrap();
    let costs = queries::cast_info(&s, cup, false).unwrap().keyword_costs;
    let costs: Vec<_> = costs.into_iter().map(|k| (k.cost, k.instance)).collect();
    // Poison the Cup is {1}{B}{B}, foretell {1}{B}.
    assert_eq!(
        costs,
        [
            ("{B}{B}".to_string(), Some(0)),
            ("{1}{B}".to_string(), Some(1))
        ]
    );
}

/// Ethereal Valkyrie triggers as it attacks too.
#[test]
fn ethereal_valkyrie_foretells_as_it_attacks() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ETHEREAL_VALKYRIE])
        .unknown_library(P0, 9)
        .build();
    let valkyrie = bf(&s, P0, &ETHEREAL_VALKYRIE);
    let s = resolve_top(&attack(&s, P0, &[valkyrie], P1));
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![s.player(P0).hand[0]])
    } else {
        s
    };
    assert_eq!(s.exile.len(), 1);
    assert!(s.object(s.exile[0]).unwrap().foretold_turn.is_some());
}

fn spirits(s: &GameState) -> usize {
    s.permanents()
        .filter(|o| o.card.is_token && o.card.name.starts_with("Spirit") && o.controller == P0)
        .count()
}

/// Ranar the Ever-Watchful: the first foretell each turn is free, and
/// foretelling makes a Spirit.
#[test]
fn ranar_foretells_the_first_card_for_free() {
    let s = Scenario::new()
        .battlefield(P0, &[RANAR_THE_EVER_WATCHFUL])
        .hand(P0, &[CRUSH_THE_WEAK, CRUSH_THE_WEAK])
        .build();
    let foretell = |s: &GameState| {
        let foretell = GameAction::Foretell {
            player: P0,
            card: s.find_in_hand(P0, &CRUSH_THE_WEAK).unwrap(),
            payment: Payment::default(),
        };
        apply(s, foretell, &ApplyFlags::NONE)
    };
    let s = foretell(&s).unwrap();
    assert!(foretell(&s).is_err(), "the second costs {{2}}");
    assert_eq!(s.stack.len(), 1);
    assert_eq!(spirits(&resolve_top(&s)), 1);
}

/// Ranar: a spell you control exiling permanents, whoever controls them,
/// triggers it once; an opponent's doesn't.
#[test]
fn ranar_watches_permanents_you_exile() {
    let board = || {
        plenty(plenty(Scenario::new(), P0), P1)
            .battlefield(P0, &[RANAR_THE_EVER_WATCHFUL, BEAR_CUB])
            .battlefield(P1, &[HILL_GIANT])
    };
    let s = board().hand(P0, &[SWORDS_TO_PLOWSHARES]).build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = play(&s, P0, &SWORDS_TO_PLOWSHARES, vec![Target::Object(giant)]);
    assert_eq!(s.stack.len(), 1);
    assert_eq!(spirits(&resolve_top(&s)), 1);
    let s = board()
        .active_player(P1)
        .hand(P1, &[SWORDS_TO_PLOWSHARES])
        .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    let s = play(&s, P1, &SWORDS_TO_PLOWSHARES, vec![Target::Object(cub)]);
    assert!(s.stack.is_empty() && s.exile.len() == 1);
    let s = board().hand(P0, &[MERCILESS_EVICTION]).build();
    let id = s.find_in_hand(P0, &MERCILESS_EVICTION).unwrap();
    let modes = GameAction::cast(P0, id).mode(1);
    let s = act(&s, modes.payment(Payment::from_pool()).build());
    let s = resolve_top(&s);
    assert_eq!(s.exile.len(), 3);
    assert_eq!(s.stack.len(), 1, "once, leaving with them (603.10a)");
}
