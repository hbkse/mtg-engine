//! Behaviour tests for the black Teenage Mutant Ninja Turtles Eternal (TMC)
//! cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn pizzasaur(extra: u32) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[SOL_RING])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .counters(P0, &SOL_RING, CounterKind::Named("charge".into()), extra)
        .counters(P1, &HILL_GIANT, CounterKind::PlusOnePlusOne, 5)
        .hand(P0, &[DIMENSION_X_PIZZASAUR])
        .card_in_hand(
            P0,
            CardDefinition::instant(OracleId::new("test-scour"), "Test Scour", "{0}").spell(
                vec![],
                Effect::RemoveAllCounters(Objects::Matching(ObjectFilter::permanent())),
            ),
        )
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = play(&s, P0, &DIMENSION_X_PIZZASAUR, vec![]);
    let itself = Target::Object(bf(&s, P0, &DIMENSION_X_PIZZASAUR));
    resolve_top(&choose_targets(&s, P0, vec![itself]))
}

/// Dimension X Pizzasaur: the second ability counts every counter among your
/// permanents, the two just put included, and not the opponent's.
#[test]
fn dimension_x_pizzasaur_destroys_up_to_the_counters() {
    let aim = |s: &GameState, card: &OracleId| {
        apply(
            s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bf(s, P1, card))],
            },
            &ApplyFlags::NONE,
        )
    };
    let two = pizzasaur(0);
    assert_eq!(counters(&two, bf(&two, P0, &DIMENSION_X_PIZZASAUR)), 2);
    assert!(
        aim(&two, &HILL_GIANT).is_err(),
        "mana value 4, two counters"
    );
    let s = resolve_top(&aim(&two, &GRIZZLY_BEARS).unwrap());
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    let s = resolve_top(&aim(&pizzasaur(2), &HILL_GIANT).unwrap());
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    // "Up to one".
    let s = resolve_stack(&choose_targets(&two, P0, vec![]));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Dimension X Pizzasaur: the number is counted again as the second ability
/// resolves (rule 608.2b).
#[test]
fn dimension_x_pizzasaur_target_can_become_illegal() {
    let s = pizzasaur(0);
    let bears = Target::Object(bf(&s, P1, &GRIZZLY_BEARS));
    let s = choose_targets(&s, P0, vec![bears]);
    let scour = s.find_in_hand_named(P0, "Test Scour").unwrap();
    let s = resolve_stack(&cast_from(&s, P0, scour, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Dimension X Pizzasaur: eaten, 3 life from the opponent to you.
#[test]
fn dimension_x_pizzasaur_drains() {
    let s = Scenario::new()
        .battlefield(P0, &[DIMENSION_X_PIZZASAUR])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = resolve_top(
        &use_ability(&s, P0, &DIMENSION_X_PIZZASAUR, "You gain 3 life", vec![]).unwrap(),
    );
    assert_eq!((s.player(P0).life, s.player(P1).life), (23, 17));
    assert!(s.find_in_graveyard(P0, &DIMENSION_X_PIZZASAUR).is_some());
}

/// Foot Chopper: comes on a flying 1/1 Ninja.
#[test]
fn foot_chopper_comes_with_a_ninja() {
    let s = Scenario::new()
        .hand(P0, &[FOOT_CHOPPER])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = resolve_top(&play(&s, P0, &FOOT_CHOPPER, vec![]));
    let ninja = s.find_on_battlefield_named(P0, "Ninja Token").unwrap();
    assert_eq!(pt(&s, ninja), (1, 1));
    assert!(s.has_keyword(ninja, Keyword::Flying));
}

/// Foot Chopper: the creature that connected may be sacrificed for cards
/// equal to its power as it last was, counters included.
#[test]
fn foot_chopper_sacrifices_for_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT])
        .attached(P0, &FOOT_CHOPPER, P0, &HILL_GIANT)
        .counters(P0, &HILL_GIANT, CounterKind::PlusOnePlusOne, 2)
        .unknown_library(P0, 9)
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = resolve_top(&hit_unblocked(&s, giant));
    assert_eq!(s.player(P1).life, 15);
    let no = choose(&s, P0, vec![]);
    assert!(no.player(P0).hand.is_empty());
    assert!(no.find_on_battlefield(P0, &HILL_GIANT).is_some());
    let yes = choose(&s, P0, vec![giant]);
    assert_eq!(yes.player(P0).hand.len(), 5);
    assert!(yes.find_in_graveyard(P0, &HILL_GIANT).is_some());
    assert!(yes.find_on_battlefield(P0, &FOOT_CHOPPER).is_some());
}

/// Game Over: {2} less when either player is at half the starting life
/// total or less.
#[test]
fn game_over_is_cheaper_at_half_life() {
    let with = |mine, theirs, mana| {
        let s = Scenario::new()
            .life(P0, mine)
            .life(P1, theirs)
            .battlefield(P0, &[GRIZZLY_BEARS, SOL_RING])
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[GAME_OVER])
            .mana(P0, ManaType::Black, mana)
            .build();
        try_cast(&s, P0, &GAME_OVER, vec![], Payment::from_pool())
    };
    assert!(with(11, 11, 3).is_err());
    assert!(with(11, 11, 5).is_ok());
    assert!(with(10, 20, 3).is_ok());
    let s = resolve_top(&with(20, 10, 3).unwrap());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_some());
}

/// Rat King: a Rat for each nontoken creature of yours that leaves, to any
/// zone, Rat King included; none for tokens or the opponent's.
#[test]
fn rat_king_makes_rats() {
    let sweep = |to_hand: bool| {
        let all = Objects::Matching(ObjectFilter::creature());
        CardDefinition::instant(OracleId::new("test-sweep"), "Test Sweep", "{0}").spell(
            vec![],
            if to_hand {
                Effect::ReturnToHand(all)
            } else {
                Effect::Destroy(all)
            },
        )
    };
    for to_hand in [true, false] {
        let s = Scenario::new()
            .battlefield(P0, &[RAT_KING_PALE_PIPER, GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT])
            .permanent(
                P0,
                CardDefinition::creature_token("Test Thing", &[], &["Construct"], 1, 1),
            )
            .card_in_hand(P0, sweep(to_hand))
            .build();
        let card = s.find_in_hand_named(P0, "Test Sweep").unwrap();
        let s = resolve_stack(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
        let rats = s
            .permanents()
            .filter(|o| o.card.name == "Rat Token")
            .count();
        assert_eq!(rats, 2);
    }
}

/// Rat King: {2} and a token for a card; a nontoken permanent won't do.
#[test]
fn rat_king_trades_a_token_for_a_card() {
    let s = Scenario::new()
        .battlefield(P0, &[RAT_KING_PALE_PIPER, GRIZZLY_BEARS])
        .permanent(
            P0,
            CardDefinition::creature_token("Test Thing", &[], &["Construct"], 1, 1),
        )
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Black, 2)
        .build();
    let king = bf(&s, P0, &RAT_KING_PALE_PIPER);
    let i = ability_index(&s, king, "Sacrifice a token");
    let with = |id| activate(&s, P0, king, i, vec![], sacrificing(id));
    assert!(with(bf(&s, P0, &GRIZZLY_BEARS)).is_err());
    let token = s
        .permanents()
        .find(|o| o.card.is_token && o.controller == P0)
        .unwrap()
        .id;
    let s = resolve_stack(&with(token).unwrap());
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.find_on_battlefield_named(P0, "Rat Token").is_none());
}

/// Shredder: with two players nobody else is attacked, and combat damage
/// takes half of what life is left, rounded up.
#[test]
fn shredder_halves_life() {
    let s = Scenario::new()
        .battlefield(P0, &[SHREDDER_SHADOW_MASTER])
        .step(Step::DeclareAttackers)
        .build();
    let shredder = bf(&s, P0, &SHREDDER_SHADOW_MASTER);
    let s = attack(&s, P0, &[shredder], P1);
    assert_eq!(s.stack.len(), 1, "attacking a player");
    let s = resolve_top(&s);
    assert_eq!(s.permanents_controlled_by(P0).len(), 1);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 7, "15, less 8");
}

/// Swift Demise: the damaged creatures of the opponent, that one and those
/// from earlier this turn, are destroyed; yours aren't.
#[test]
fn swift_demise_finishes_the_damaged() {
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS, SERRA_ANGEL])
        .hand(P0, &[LIGHTNING_BOLT, SWIFT_DEMISE])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Black, 3)
        .build();
    let theirs = Target::Object(bf(&s, P1, &SERRA_ANGEL));
    let bolt = Payment::from_pool();
    let s = resolve_top(&cast(&s, P0, &LIGHTNING_BOLT, vec![theirs], bolt));
    let at = |t| resolve_top(&cast(&s, P0, &SWIFT_DEMISE, vec![t], Payment::from_pool()));
    let giant = at(Target::Object(bf(&s, P1, &HILL_GIANT)));
    assert!(giant.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert!(giant.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert!(giant.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    let mine = at(Target::Object(bf(&s, P0, &SERRA_ANGEL)));
    assert!(mine.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    assert!(mine.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

/// Splinter, the Mentor: himself or another nontoken creature of yours
/// leaving, by dying or not, makes a Mutagen.
#[test]
fn splinter_the_mentor_mourns_with_mutagen() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[SPLINTER_THE_MENTOR, GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[UNSUMMON]),
        P0,
    )
    .build();
    for (player, card, n) in [
        (P0, SPLINTER_THE_MENTOR, 1),
        (P0, GRIZZLY_BEARS, 1),
        (P1, HILL_GIANT, 0),
    ] {
        let at = vec![Target::Object(bf(&s, player, &card))];
        let s = resolve_stack(&play(&s, P0, &UNSUMMON, at));
        let mutagens = ObjectFilter::permanent().subtype("Mutagen");
        assert_eq!(s.objects_matching(&mutagens, P0, None).len(), n);
    }
}

/// Bebop, Skull & Crossbones: X is all the counters on him, of any kind, for
/// both the cards and the life.
#[test]
fn bebop_draws_for_every_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[BEBOP_SKULL_CROSSBONES])
        .counters(P0, &BEBOP_SKULL_CROSSBONES, CounterKind::PlusOnePlusOne, 2)
        .counters(
            P0,
            &BEBOP_SKULL_CROSSBONES,
            CounterKind::Named("shield".into()),
            1,
        )
        .unknown_library(P0, 5)
        .build();
    let bebop = bf(&s, P0, &BEBOP_SKULL_CROSSBONES);
    let asked = resolve_top(&hit_unblocked(&s, bebop));
    let after = |s: GameState| (s.player(P0).hand.len(), s.player(P0).life);
    assert_eq!(after(option(&asked, P0, 1)), (3, 17));
    assert_eq!(after(option(&asked, P0, 0)), (0, 20));
}

/// Partner with Rocksteady: the player targeted may search for that card.
#[test]
fn bebop_finds_rocksteady() {
    let s = Scenario::new()
        .hand(P0, &[BEBOP_SKULL_CROSSBONES])
        .library(P0, &[GRIZZLY_BEARS, ROCKSTEADY_MUTANT_MARAUDER])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = play(&s, P0, &BEBOP_SKULL_CROSSBONES, vec![]);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P0)]));
    let s = option(&s, P0, 1);
    let card = find_in_library(&s, P0, &ROCKSTEADY_MUTANT_MARAUDER).unwrap();
    let s = choose(&s, P0, vec![card]);
    assert!(s.find_in_hand(P0, &ROCKSTEADY_MUTANT_MARAUDER).is_some());
}
