//! New Capenna Commander, black cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// How many permanents with this name `player` controls.
fn named(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .count()
}

/// Bellowing Mauler: each player, you included, sacrifices a nontoken
/// creature or loses 4 life.
#[test]
fn bellowing_mauler_asks_each_player_for_a_creature() {
    let s = plenty(Scenario::new(), P1)
        .battlefield(P0, &[BELLOWING_MAULER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P1, &[RAISE_THE_ALARM])
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = act(&s, GameAction::pass(P0));
    let s = play(&s, P1, &RAISE_THE_ALARM, vec![]);
    let soldier = s.find_on_battlefield_named(P1, "Soldier Token").unwrap();
    let s = through_end_step(&s);
    let s = choose(&s, P0, vec![]);
    let token = GameAction::ChooseObjects {
        player: P1,
        objects: vec![soldier],
    };
    assert!(apply(&s, token, &ApplyFlags::NONE).is_err(), "nontoken");
    let paid = choose(&s, P1, vec![bears]);
    assert_eq!((paid.player(P0).life, paid.player(P1).life), (16, 20));
    let not = choose(&s, P1, vec![]);
    assert_eq!((not.player(P0).life, not.player(P1).life), (16, 16));
    bf(&not, P1, &GRIZZLY_BEARS);
}

/// Body Count: spectacle only once an opponent has lost life; a card for
/// each creature that died under your control, not theirs.
#[test]
fn body_count_draws_for_your_dead_creatures() {
    let spectacle = || Payment {
        alternative: Some(AlternativeCost::Printed),
        ..Payment::from_pool()
    };
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 4)
        .mana(P0, ManaType::Black, 1)
        .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[BODY_COUNT, SHOCK, SHOCK, SHOCK, SHOCK])
        .library(P0, &[FOREST; 5])
        .build();
    let kill = |s: &GameState, id| resolve_stack(&play(s, P0, &SHOCK, vec![Target::Object(id)]));
    let s = kill(&s, bf(&s, P0, &GRIZZLY_BEARS));
    let s = kill(&s, bf(&s, P0, &SAVANNAH_LIONS));
    let s = kill(&s, bf(&s, P1, &GRIZZLY_BEARS));
    assert!(try_cast(&s, P0, &BODY_COUNT, vec![], spectacle()).is_err());
    let s = play(&s, P0, &SHOCK, vec![Target::Player(P1)]);
    let s = resolve_top(&try_cast(&s, P0, &BODY_COUNT, vec![], spectacle()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Dogged Detective returns from the graveyard on an opponent's second
/// card of the turn, if you want it.
#[test]
fn dogged_detective_returns_on_an_opponents_second_draw() {
    let s = plenty(Scenario::new(), P0)
        .graveyard(P0, &[DOGGED_DETECTIVE])
        .hand(P0, &[ANCESTRAL_RECALL, ANCESTRAL_RECALL])
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let mine = play(&s, P0, &ANCESTRAL_RECALL, vec![Target::Player(P0)]);
    assert!(mine.stack.is_empty(), "an opponent");
    let s = play(&s, P0, &ANCESTRAL_RECALL, vec![Target::Player(P1)]);
    assert_eq!(s.stack.len(), 1, "once, on the second");
    let s = resolve_top(&s);
    let no = option(&s, P0, 0);
    assert!(no.find_in_graveyard(P0, &DOGGED_DETECTIVE).is_some());
    let yes = option(&s, P0, 1);
    assert!(yes.find_in_hand(P0, &DOGGED_DETECTIVE).is_some());
}

/// Dogged Detective: surveil 2 as it enters.
#[test]
fn dogged_detective_surveils() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[DOGGED_DETECTIVE])
        .library(P0, &[FOREST, ISLAND, SWAMP])
        .build();
    let s = resolve_top(&play(&s, P0, &DOGGED_DETECTIVE, vec![]));
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert_eq!(s.player(P0).library.len(), 2);
}

/// Make an Example: the opponent makes the piles, you choose the one they
/// sacrifice.
#[test]
fn make_an_example_sacrifices_the_pile_you_choose() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[ORNITHOPTER])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT, SERRA_ANGEL, SOL_RING])
        .hand(P0, &[MAKE_AN_EXAMPLE])
        .build();
    let (bears, giant) = (bf(&s, P1, &GRIZZLY_BEARS), bf(&s, P1, &HILL_GIANT));
    let s = play(&s, P0, &MAKE_AN_EXAMPLE, vec![]);
    let s = choose(&s, P1, vec![bears, giant]);
    let first = option(&s, P0, 0);
    assert!(first.pending.is_none());
    bf(&first, P1, &SERRA_ANGEL);
    assert_eq!(first.player(P1).graveyard.len(), 2);
    let second = option(&s, P0, 1);
    assert!(second.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert_eq!(second.player(P1).graveyard.len(), 1);
    bf(&second, P1, &SOL_RING);
    bf(&second, P0, &ORNITHOPTER);
}

/// Mari: the opponent's dead creature is exiled with a hit counter, which
/// one of your Rogues, dealing them combat damage, may trade for a card and
/// two Treasures.
#[test]
fn mari_collects_on_her_hits() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[MARI_THE_KILLING_QUILL, DOGGED_DETECTIVE, HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[SHOCK, SHOCK])
        .unknown_library(P0, 5)
        .build();
    let (rogue, giant) = (bf(&s, P0, &DOGGED_DETECTIVE), bf(&s, P0, &HILL_GIANT));
    assert!(s.has_keyword(bf(&s, P0, &MARI_THE_KILLING_QUILL), Keyword::Deathtouch));
    assert!(s.has_keyword(rogue, Keyword::Deathtouch));
    assert!(!s.has_keyword(giant, Keyword::Deathtouch));
    let theirs = Target::Object(bf(&s, P1, &GRIZZLY_BEARS));
    let s = resolve_stack(&play(&s, P0, &SHOCK, vec![theirs]));
    let hit = |s: &GameState| {
        let id = exiled(s, &GRIZZLY_BEARS);
        s.object(id)
            .unwrap()
            .counter(&CounterKind::Named("hit".into()))
    };
    assert_eq!(hit(&s), 1);
    let s = resolve_top(&hit_unblocked(&s, rogue));
    let hand = s.player(P0).hand.len();
    let no = choose(&s, P0, vec![]);
    assert_eq!((hit(&no), no.player(P0).hand.len()), (1, hand));
    let yes = choose(&s, P0, vec![exiled(&s, &GRIZZLY_BEARS)]);
    assert_eq!((hit(&yes), yes.player(P0).hand.len()), (0, hand + 1));
    assert_eq!(named(&yes, P0, "Treasure Token"), 2);
}

/// Misfortune Teller: a Rogue for a creature card, a Treasure for a land
/// card, both for a land creature, 3 life for anything else.
#[test]
fn misfortune_teller_pays_by_the_kind_of_card() {
    let cards = [GRIZZLY_BEARS, FOREST, DRYAD_ARBOR, SHOCK];
    let s = plenty(Scenario::new(), P0)
        .graveyard(P1, &cards)
        .hand(P0, &[MISFORTUNE_TELLER])
        .build();
    let s = play(&s, P0, &MISFORTUNE_TELLER, vec![]);
    for (card, (rogues, treasures, life)) in
        cards
            .iter()
            .zip([(1, 0, 20), (0, 1, 20), (1, 1, 20), (0, 0, 23)])
    {
        let id = s.find_in_graveyard(P1, card).unwrap();
        let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(id)]));
        exiled(&s, card);
        assert_eq!(named(&s, P0, "Rogue Token"), rogues);
        assert_eq!(named(&s, P0, "Treasure Token"), treasures);
        assert_eq!(s.player(P0).life, life);
    }
}

/// Protection Racket: the opponent pays the revealed card's mana value in
/// life to exile it, or you get it.
#[test]
fn protection_racket_exiles_the_card_only_if_they_pay() {
    let s = Scenario::new()
        .battlefield(P0, &[PROTECTION_RACKET])
        .library(P0, &[HILL_GIANT]);
    let s = resolve_top(&at_upkeep_of(s, P0));
    let paid = pay(&s, P1, Some(Payment::default()));
    assert_eq!(paid.player(P1).life, 16);
    exiled(&paid, &HILL_GIANT);
    let kept = pay(&s, P1, None);
    assert_eq!(kept.player(P1).life, 20);
    assert!(kept.find_in_hand(P0, &HILL_GIANT).is_some());
}

/// Waste Management: two cards from one graveyard, or kicked a player's
/// whole graveyard; a Rogue for each creature card.
#[test]
fn waste_management_exiles_cards_and_makes_rogues() {
    let s = plenty(Scenario::new(), P0)
        .graveyard(P0, &[HILL_GIANT])
        .graveyard(P1, &[GRIZZLY_BEARS, SERRA_ANGEL, SHOCK])
        .hand(P0, &[WASTE_MANAGEMENT])
        .build();
    let card = |p, c: &OracleId| Target::Object(s.find_in_graveyard(p, c).unwrap());
    let on = |targets, payment| try_cast(&s, P0, &WASTE_MANAGEMENT, targets, payment);
    let kicked = || Payment {
        additional: vec![AdditionalCost::Kicker { times: 1 }],
        ..Payment::from_pool()
    };
    let across = vec![card(P0, &HILL_GIANT), card(P1, &SHOCK)];
    assert!(on(across, Payment::from_pool()).is_err());
    let two = vec![card(P1, &GRIZZLY_BEARS), card(P1, &SHOCK)];
    let two = resolve_top(&on(two, Payment::from_pool()).unwrap());
    assert_eq!(two.exile.len(), 2);
    assert_eq!(named(&two, P0, "Rogue Token"), 1);
    let all = resolve_top(&on(vec![Target::Player(P1)], kicked()).unwrap());
    assert_eq!(all.exile.len(), 3);
    assert_eq!(named(&all, P0, "Rogue Token"), 2);
    assert!(all.find_in_graveyard(P0, &HILL_GIANT).is_some());
}

/// Wave of Rats comes back only if it dealt combat damage to a player this
/// turn, as a new creature.
#[test]
fn wave_of_rats_returns_after_connecting() {
    let s = Scenario::new()
        .battlefield(P0, &[WAVE_OF_RATS, MOUNTAIN])
        .hand(P0, &[SHOCK])
        .build();
    let rats = bf(&s, P0, &WAVE_OF_RATS);
    let mountain = bf(&s, P0, &MOUNTAIN);
    let shock = |s: &GameState| {
        let targets = vec![Target::Object(rats)];
        let s = cast(s, P0, &SHOCK, targets, Payment::tap(&[mountain]));
        resolve_stack(&resolve_top(&s))
    };
    let dead = shock(&s);
    assert!(dead.find_in_graveyard(P0, &WAVE_OF_RATS).is_some());
    let back = shock(&hit_unblocked(&s, rats));
    assert_eq!(back.player(P1).life, 16);
    assert_ne!(bf(&back, P0, &WAVE_OF_RATS), rats);
}

/// Writ of Return: the creature enters tapped; the card goes encoded on a
/// creature, whose hit casts a copy.
#[test]
fn writ_of_return_reanimates_again_from_the_copy() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .graveyard(P0, &[SERRA_ANGEL, HILL_GIANT])
        .hand(P0, &[WRIT_OF_RETURN])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let card =
        |s: &GameState, c: &OracleId| vec![Target::Object(s.find_in_graveyard(P0, c).unwrap())];
    let s = play(&s, P0, &WRIT_OF_RETURN, card(&s, &SERRA_ANGEL));
    assert!(s.object(bf(&s, P0, &SERRA_ANGEL)).unwrap().tapped);
    let s = choose(&s, P0, vec![bears]);
    exiled(&s, &WRIT_OF_RETURN);
    let s = resolve_top(&hit_unblocked(&s, bears));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::CastCopy { copy, .. },
        ..
    }) = &s.pending
    else {
        panic!("cast the copy: {:?}", s.pending);
    };
    let s = resolve_top(&cast_from(&s, P0, *copy, card(&s, &HILL_GIANT), free()).unwrap());
    assert!(s.object(bf(&s, P0, &HILL_GIANT)).unwrap().tapped);
}

/// Xander's Pact: with casualty the opponent exiles two cards; you may cast
/// them this turn for life only, and not play lands.
#[test]
fn xanders_pact_casts_their_top_cards_for_life() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[XANDERS_PACT])
        .library(P1, &[HILL_GIANT, FOREST, ISLAND, ISLAND])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let casualty = Payment {
        additional: vec![AdditionalCost::Casualty(bears)],
        ..Payment::from_pool()
    };
    let s = resolve_stack(&cast(&s, P0, &XANDERS_PACT, vec![], casualty));
    let (giant, forest) = (exiled(&s, &HILL_GIANT), exiled(&s, &FOREST));
    let land = GameAction::play_land(P0, forest).build();
    assert!(apply(&s, land, &ApplyFlags::NONE).is_err());
    assert!(cast_from(&s, P0, giant, vec![], Payment::from_pool()).is_err());
    let life = Payment {
        alternative: Some(AlternativeCost::LifeEqualToManaValue),
        ..Payment::default()
    };
    let s = resolve_top(&cast_from(&s, P0, giant, vec![], life).unwrap());
    assert_eq!(s.player(P0).life, 16);
    bf(&s, P0, &HILL_GIANT);
}

/// Lethal Scheme: only the creatures tapped for convoke connive, and only
/// after the target is destroyed.
#[test]
fn lethal_scheme_connives_its_convokers() {
    let s = Scenario::new()
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[LETHAL_SCHEME, SHOCK])
        .library(P0, &[FOREST, FOREST])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let paid = Payment {
        additional: vec![AdditionalCost::Convoke(vec![bears])],
        ..Payment::tap(&s.find_all_on_battlefield(P0, &SWAMP))
    };
    let angel = Target::Object(bf(&s, P1, &SERRA_ANGEL));
    let s = resolve_top(&cast(&s, P0, &LETHAL_SCHEME, vec![angel], paid));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    let s = choose(&s, P0, vec![shock]);
    assert!(s.pending.is_none());
    assert_eq!(pt(&s, bears), (3, 3), "a nonland card was discarded");
    assert_eq!(pt(&s, bf(&s, P0, &HILL_GIANT)), (3, 3));
    assert_eq!(s.player(P0).library.len(), 1);
}
