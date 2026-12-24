//! Behaviour tests for the red Lorwyn Eclipsed Commander (ECC) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Village Pillagers: "Wither"; "When this creature enters, it deals 1
/// damage to each creature your opponents control"; "Whenever a creature an
/// opponent controls with a counter on it dies, you create a tapped
/// Treasure token."
#[test]
fn village_pillagers_wither_and_pay_out_a_treasure() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[VILLAGE_PILLAGERS, MURDER, MURDER])
        .battlefield(P0, &[LLANOWAR_ELVES])
        .battlefield(P1, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .build();
    let elves = bf(&s, P0, &LLANOWAR_ELVES);
    let s = resolve_stack(&cast(
        &s,
        P0,
        &VILLAGE_PILLAGERS,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(pt(&s, elves), (1, 1), "your creatures are spared");
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    assert_eq!(pt(&s, bears), (1, 1), "damage as a -1/-1 counter");
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
    let treasures = |s: &GameState| {
        s.permanents()
            .filter(|o| o.controller == P0 && o.card.is_token)
            .map(|o| o.tapped)
            .collect::<Vec<_>>()
    };
    assert_eq!(treasures(&s), [true]);
    let kill = |s: &GameState, id| {
        resolve_stack(&cast(
            s,
            P0,
            &MURDER,
            vec![Target::Object(id)],
            Payment::from_pool(),
        ))
    };
    let s = kill(&s, bears);
    assert_eq!(treasures(&s).len(), 2);
    let s = kill(&s, elves);
    assert_eq!(treasures(&s).len(), 2, "not your own creature");
}

/// Village Pillagers: a creature with no counter on it is worth nothing.
#[test]
fn village_pillagers_need_a_counter() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[MURDER])
        .battlefield(P0, &[VILLAGE_PILLAGERS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty());
}

/// Impulsivity: a sorcery from either graveyard, cast for free as the
/// ability resolves, and exiled; declined, it stays.
#[test]
fn impulsivity_casts_from_any_graveyard() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[IMPULSIVITY])
        .graveyard(P0, &[SHOCK, GRIZZLY_BEARS])
        .graveyard(P1, &[DIVINATION])
        .unknown_library(P0, 4)
        .build();
    let theirs = s.find_in_graveyard(P1, &DIVINATION).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = play(&s, P0, &IMPULSIVITY, vec![]);
    let to = |id| GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(id)],
    };
    assert!(apply(&s, to(bears), &ApplyFlags::NONE).is_err());
    let s = resolve_top(&act(&s, to(theirs)));
    let declined = option(&s, P0, 0);
    assert!(declined.find_in_graveyard(P1, &DIVINATION).is_some());
    let s = cast_from(&s, P0, theirs, vec![], free()).unwrap();
    let s = resolve_stack(&s);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert!(s.find_in_graveyard(P1, &DIVINATION).is_none());
    exiled(&s, &DIVINATION);
}

/// Impulsivity: a spell with {X} is cast with X = 0. Encored, it casts one
/// again.
#[test]
fn impulsivity_x_is_zero() {
    let s = plenty(Scenario::new(), P0)
        .graveyard(P0, &[IMPULSIVITY, BLAZE])
        .build();
    let blaze = s.find_in_graveyard(P0, &BLAZE).unwrap();
    let s = activate_from_graveyard(&s, P0, &IMPULSIVITY, "Encore", Payment::from_pool());
    let s = match s.pending {
        Some(Decision::TriggerTargets { .. }) => {
            choose_targets(&s, P0, vec![Target::Object(blaze)])
        }
        _ => s,
    };
    let s = resolve_top(&s);
    let cast = |x| {
        let action = GameAction::cast(P0, blaze)
            .targets(vec![Target::Player(P1)])
            .x(x)
            .payment(free());
        apply(&s, action.build(), &ApplyFlags::NONE)
    };
    assert!(cast(1).is_err());
    let s = resolve_stack(&cast(0).unwrap());
    assert_eq!(s.player(P1).life, 20);
    exiled(&s, &BLAZE);
}

/// `card` cast from hand for the `instance`-th evoke cost offered.
fn evoke(s: &GameState, card: &OracleId, instance: Option<usize>) -> GameState {
    let id = s.find_in_hand(P0, card).unwrap();
    let payment = Payment {
        alternative: Some(AlternativeCost::Evoke),
        alternative_instance: instance,
        ..Payment::from_pool()
    };
    cast_from(s, P0, id, vec![], payment).unwrap_or_else(|e| panic!("{e}"))
}

fn seers(s: &GameState) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.card.name == "Cloudkin Seer")
        .map(|o| o.id)
        .collect()
}

/// Ashling, the Limitless: an Elemental evoked for {4} is sacrificed, and a
/// token copy with haste takes its place until your next end step, unless you
/// pay {W}{U}{B}{R}{G}. The token, sacrificed, isn't copied.
#[test]
fn ashling_evokes_elementals_and_copies_what_you_sacrifice() {
    let s = pool_for(Scenario::new(), P0, "{4}")
        .battlefield(P0, &[ASHLING_THE_LIMITLESS])
        .hand(P0, &[CLOUDKIN_SEER, GRIZZLY_BEARS])
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let offered = |card| queries::cast_info(&s, card, false).unwrap().keyword_costs;
    assert!(offered(bears).is_empty(), "not an Elemental");
    let s = resolve_top(&evoke(&s, &CLOUDKIN_SEER, None));
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    assert_eq!(s.stack.len(), 2, "its draw and the sacrifice");
    let s = resolve_stack(&s);
    let [token] = seers(&s)[..] else {
        panic!("{:?}", seers(&s))
    };
    assert!(s.object(token).unwrap().card.is_token);
    assert!(s.has_keyword(token, Keyword::Haste) && s.has_keyword(token, Keyword::Flying));
    assert_eq!(s.player(P0).hand.len(), 3, "the Bears and two draws");
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.pending.is_some());
    assert_eq!(s.turn.number, 1);
    let gone = pay(&s, P0, None);
    assert!(seers(&gone).is_empty());
    assert!(gone.stack.is_empty(), "a token isn't copied");
    let rich = pool_for(Scenario::new(), P0, "{W}{U}{B}{R}{G}").add_to(&s);
    let kept = pay(&rich, P0, Some(Payment::from_pool()));
    assert_eq!(seers(&kept), [token]);
    let kept = advance_until(&kept, |s| s.turn.number == 3 && s.turn.step == Step::End);
    assert!(
        kept.stack.is_empty() && seers(&kept) == [token],
        "only once"
    );
    assert!(!kept.has_keyword(token, Keyword::Haste));
}

/// Ashling: a spell with evoke of its own has both costs, and is sacrificed
/// once; a card that isn't cast from hand has none.
#[test]
fn ashling_adds_to_an_evoke_cost_of_its_own() {
    let s = pool_for(Scenario::new(), P0, "{2}{U}{1}")
        .battlefield(P0, &[ASHLING_THE_LIMITLESS])
        .hand(P0, &[MULLDRIFTER])
        .unknown_library(P0, 9)
        .build();
    for (instance, left) in [(0, 1), (1, 0)] {
        let s = resolve_top(&evoke(&s, &MULLDRIFTER, Some(instance)));
        assert_eq!(s.player(P0).mana_pool.total(), left);
        assert_eq!(s.stack.len(), 2, "its draw and one sacrifice");
        let s = resolve_stack(&s);
        assert_eq!(s.player(P0).hand.len(), 4, "the token draws too");
    }
}

/// Ashling: a nontoken Elemental sacrificed to anything is copied; one that
/// dies otherwise isn't.
#[test]
fn ashling_wants_a_sacrifice() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[ASHLING_THE_LIMITLESS, CLOUDKIN_SEER])
        .hand(P0, &[MURDER, ALTARS_REAP])
        .unknown_library(P0, 9)
        .build();
    let seer = seers(&s)[0];
    let killed = resolve_stack(&play(&s, P0, &MURDER, vec![Target::Object(seer)]));
    assert!(seers(&killed).is_empty());
    let reap = s.find_in_hand(P0, &ALTARS_REAP).unwrap();
    let payment = Payment {
        additional: vec![AdditionalCost::Sacrifice(seer)],
        ..Payment::from_pool()
    };
    let s = cast_from(&s, P0, reap, vec![], payment).unwrap();
    assert_eq!(s.stack.len(), 2);
    assert_eq!(seers(&resolve_top(&s)).len(), 1);
}
