//! Behaviour tests for the green Lorwyn Eclipsed Commander (ECC) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Elemental Spectacle: "Create a number of 5/5 red and green Elemental
/// creature tokens equal to the number of colors among permanents you
/// control. Then you gain life equal to the number of creatures you
/// control."
#[test]
fn elemental_spectacle_counts_the_new_elementals_for_life() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[ELEMENTAL_SPECTACLE])
        .battlefield(P0, &[SERRA_ANGEL, LLANOWAR_ELVES, FOREST])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ELEMENTAL_SPECTACLE,
        vec![],
        Payment::from_pool(),
    ));
    let elementals: Vec<_> = s
        .permanents()
        .filter(|o| o.card.is_token)
        .map(|o| o.id)
        .collect();
    assert_eq!(elementals.len(), 2, "white and green; the Forest has none");
    assert_eq!(pt(&s, elementals[0]), (5, 5));
    assert_eq!(s.player(P0).life, 24, "two tokens, the Angel, the Elves");
}

/// Ferrafor, Young Yew: "When Ferrafor enters, create a number of 1/1 green
/// Saproling creature tokens equal to the number of counters among
/// creatures target player controls."
#[test]
fn ferrafor_makes_a_saproling_for_each_counter() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[FERRAFOR_YOUNG_YEW])
        .battlefield(P0, &[LLANOWAR_ELVES, WICKERSMITHS_TOOLS])
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .counters(P0, &LLANOWAR_ELVES, CounterKind::PlusOnePlusOne, 1)
        .counters(P0, &WICKERSMITHS_TOOLS, CounterKind::lore(), 5)
        .counters(P1, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 2)
        .counters(P1, &SERRA_ANGEL, CounterKind::MinusOneMinusOne, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FERRAFOR_YOUNG_YEW,
        vec![],
        Payment::from_pool(),
    ));
    let saprolings = |target: PlayerId| {
        let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(target)]));
        s.permanents()
            .filter(|o| o.controller == P0 && o.card.is_token)
            .count()
    };
    assert_eq!(saprolings(P1), 3, "every kind of counter");
    assert_eq!(saprolings(P0), 1, "only creatures");
}

/// Ferrafor, Young Yew: "{T}: Double the number of each kind of counter on
/// target creature."
#[test]
fn ferrafor_doubles_each_kind_of_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[FERRAFOR_YOUNG_YEW])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .counters(P1, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 3)
        .counters(P1, &GRIZZLY_BEARS, CounterKind::lore(), 1)
        .build();
    let ferrafor = bf(&s, P0, &FERRAFOR_YOUNG_YEW);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let i = ability_index(&s, ferrafor, "Double the number");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            ferrafor,
            i,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    let o = s.object(bears).unwrap();
    assert_eq!(o.counter(&CounterKind::PlusOnePlusOne), 6);
    assert_eq!(o.counter(&CounterKind::lore()), 2);
}

fn covenant() -> GameState {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[PUCAS_COVENANT, GRIZZLY_BEARS, SERRA_ANGEL])
        .battlefield(P0, &[ELVISH_WARRIOR])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .counters(P0, &GRIZZLY_BEARS, CounterKind::lore(), 1)
        .counters(P0, &SERRA_ANGEL, CounterKind::PlusOnePlusOne, 4)
        .hand(P0, &[MURDER, MURDER])
        .graveyard(P0, &[LLANOWAR_ELVES, HILL_GIANT, LIGHTNING_BOLT])
        .graveyard(P1, &[SAVANNAH_LIONS])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    murder(&s, bears)
}

fn murder(s: &GameState, target: ObjectId) -> GameState {
    resolve_top(&cast(
        s,
        P0,
        &MURDER,
        vec![Target::Object(target)],
        Payment::from_pool(),
    ))
}

/// Puca's Covenant: "Whenever a creature you control with a counter on it
/// dies, you may return another target permanent card with mana value less
/// than or equal to the number of counters on that creature from your
/// graveyard to your hand."
#[test]
fn pucas_covenant_returns_another_cheap_enough_permanent_card() {
    let s = covenant();
    let may_target = |player, card: &OracleId| {
        let card = s.find_in_graveyard(player, card).unwrap();
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(card)],
            },
            &ApplyFlags::NONE,
        )
        .is_ok()
    };
    assert!(
        may_target(P0, &LLANOWAR_ELVES),
        "two counters, mana value 1"
    );
    assert!(!may_target(P0, &GRIZZLY_BEARS), "another card");
    assert!(!may_target(P0, &HILL_GIANT), "mana value 4");
    assert!(!may_target(P0, &LIGHTNING_BOLT), "not a permanent card");
    assert!(!may_target(P1, &SAVANNAH_LIONS), "your graveyard");
}

/// Puca's Covenant: "Do this only once each turn."
#[test]
fn pucas_covenant_returns_one_card_a_turn() {
    let s = covenant();
    let elves = s.find_in_graveyard(P0, &LLANOWAR_ELVES).unwrap();
    let asked = resolve_top(&choose_targets(&s, P0, vec![Target::Object(elves)]));
    let yes = option(&asked, P0, 1);
    assert!(yes.find_in_hand(P0, &LLANOWAR_ELVES).is_some());
    let angel = bf(&yes, P0, &SERRA_ANGEL);
    let again = murder(&yes, angel);
    assert!(again.pending.is_none() && again.stack.is_empty());
    // Declined, it may still be done later in the turn.
    let no = option(&asked, P0, 0);
    assert!(no.find_in_hand(P0, &LLANOWAR_ELVES).is_none());
    let again = murder(&no, angel);
    assert!(again.pending.is_some());
    // A creature with no counter doesn't trigger it.
    let warrior = bf(&no, P0, &ELVISH_WARRIOR);
    let none = murder(&no, warrior);
    assert!(none.pending.is_none() && none.stack.is_empty());
}

/// Springleaf Parade: "When this enchantment enters, create X 1/1 colorless
/// Shapeshifter creature tokens with changeling"; "Creature tokens you
/// control have \"{T}: Add one mana of any color.\""
#[test]
fn springleaf_parade_makes_x_shapeshifters_that_tap_for_mana() {
    let parade = |x: u32| {
        let s = pool_for(Scenario::new(), P0, "{G}{G}")
            .mana(P0, ManaType::Colorless, x)
            .hand(P0, &[SPRINGLEAF_PARADE])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .unknown_library(P0, 3)
            .unknown_library(P1, 3)
            .build();
        resolve_stack(&cast_x(
            &s,
            P0,
            &SPRINGLEAF_PARADE,
            vec![],
            x,
            Payment::from_pool(),
        ))
    };
    assert_eq!(parade(0).permanents().count(), 2);
    let s = parade(2);
    let tokens: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.is_token)
        .map(|o| o.id)
        .collect();
    assert_eq!(tokens.len(), 2);
    assert!(s.has_keyword(tokens[0], Keyword::Changeling));
    let mana = |s: &GameState, id| {
        s.abilities_of(id)
            .iter()
            .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
    };
    assert!(mana(&s, bf(&s, P0, &GRIZZLY_BEARS)).is_none());
    let i = mana(&s, tokens[0]).unwrap();
    let tap =
        |s: &GameState| activate_for_mana(s, P0, tokens[0], i, Payment::default(), ManaType::Blue);
    assert!(tap(&s).is_err(), "summoning sick");
    let mut g = Game { s };
    g.advance_to(3, Step::PrecombatMain);
    let s = tap(&g.s).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 1);
}

/// Jubilation: creatures there as it resolves, itself included, get +2/+2
/// and trample until end of turn.
#[test]
fn jubilation_pumps_the_team() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[JUBILATION, GRIZZLY_BEARS])
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[SERRA_ANGEL])
        .unknown_library(P1, 3)
        .build();
    let s = resolve_stack(&play(&s, P0, &JUBILATION, vec![]));
    let s = resolve_stack(&play(&s, P0, &GRIZZLY_BEARS, vec![]));
    let giant = bf(&s, P0, &HILL_GIANT);
    assert_eq!(pt(&s, giant), (5, 5));
    assert!(s.has_keyword(giant, Keyword::Trample));
    assert_eq!(pt(&s, bf(&s, P0, &JUBILATION)), (7, 7));
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (2, 2), "came later");
    assert_eq!(pt(&s, bf(&s, P1, &SERRA_ANGEL)), (4, 4));
    let s = advance_until(&s, |s| s.turn.active_player == P1 && s.priority.is_some());
    assert_eq!(pt(&s, giant), (3, 3));
    assert!(!s.has_keyword(giant, Keyword::Trample));
}

/// Jubilation's encore token pumps the team as it enters.
#[test]
fn jubilation_encores() {
    let s = plenty(Scenario::new(), P0)
        .graveyard(P0, &[JUBILATION])
        .battlefield(P0, &[HILL_GIANT])
        .build();
    let s = activate_from_graveyard(&s, P0, &JUBILATION, "Encore", Payment::from_pool());
    let s = resolve_stack(&s);
    assert_eq!(pt(&s, bf(&s, P0, &HILL_GIANT)), (5, 5));
    let token = bf(&s, P0, &JUBILATION);
    let s = resolve_stack(&hit_unblocked(&s, token));
    assert_eq!(s.player(P1).life, 13);
}
