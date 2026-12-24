//! The Lord of the Rings Commander (LTC) white cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn plus_ones(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// The player's tokens of that name (rule 111.4: "Food Token").
fn tokens(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents_controlled_by(player)
        .into_iter()
        .filter(|id| s.object(*id).unwrap().card.name == format!("{name} Token"))
        .collect()
}

/// A free instant: you gain N life.
fn gain(n: i32) -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-gain"), "Gain", "{0}")
        .spell(vec![], Effect::gain_life(n))
}

fn gain_life(s: &GameState, player: PlayerId) -> GameState {
    settle(&cast(
        s,
        player,
        &OracleId::new("test-gain"),
        vec![],
        Payment::default(),
    ))
}

/// A free creature spell with these types.
fn free_creature(name: &str, types: &[&str], power: i32, toughness: i32) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new(format!("test-{name}")),
        name,
        "{0}",
        types,
        power,
        toughness,
    )
}

fn cast_free(s: &GameState, player: PlayerId, name: &str) -> GameState {
    cast(
        s,
        player,
        &OracleId::new(format!("test-{name}")),
        vec![],
        Payment::default(),
    )
}

fn food() -> CardDefinition {
    cards::token(&cards::token_ids::FOOD).unwrap()
}

/// Beregond of the Guard: "Whenever Beregond or another Human you control
/// enters, creatures you control get +1/+1 and gain vigilance until end of
/// turn."
#[test]
fn beregond_of_the_guard_pumps_when_he_or_a_human_enters() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[BEREGOND_OF_THE_GUARD])
        .card_in_hand(P0, free_creature("Human", &["Human"], 1, 1))
        .card_in_hand(P0, free_creature("Elf", &["Elf"], 1, 1))
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let (cub, theirs) = (bf(&s, P0, &BEAR_CUB), bf(&s, P1, &GRIZZLY_BEARS));
    let s = settle(&cast(
        &s,
        P0,
        &BEREGOND_OF_THE_GUARD,
        vec![],
        Payment::from_pool(),
    ));
    let beregond = bf(&s, P0, &BEREGOND_OF_THE_GUARD);
    assert_eq!((pt(&s, cub), pt(&s, beregond)), ((3, 3), (4, 4)));
    assert!(s.has_keyword(cub, Keyword::Vigilance));
    assert_eq!(pt(&s, theirs), (2, 2));
    // Another Human, once for each; an Elf doesn't do it, nor get the bonus.
    let s = settle(&cast_free(&s, P0, "Human"));
    assert_eq!(pt(&s, cub), (4, 4));
    let s = settle(&cast_free(&s, P0, "Elf"));
    assert_eq!(pt(&s, cub), (4, 4));
    assert_eq!(pt(&s, bf(&s, P0, &OracleId::new("test-Elf"))), (1, 1));
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert_eq!(pt(&s, cub), (2, 2));
    assert!(!s.has_keyword(cub, Keyword::Vigilance));
}

/// Field-Tested Frying Pan: a Food, then a Halfling holding the Pan, which
/// grows by the life you gain ("X is the amount of life you gained").
#[test]
fn field_tested_frying_pan_arms_a_halfling_that_grows_with_life() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[FIELD_TESTED_FRYING_PAN])
        .card_in_hand(P0, gain(4))
        .card_in_hand(P0, gain(2))
        .battlefield(P0, &[BEAR_CUB])
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &FIELD_TESTED_FRYING_PAN,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(tokens(&s, P0, "Food").len(), 1);
    let halfling = tokens(&s, P0, "Halfling")[0];
    let pan = bf(&s, P0, &FIELD_TESTED_FRYING_PAN);
    assert_eq!(s.object(pan).unwrap().attached_to, Some(halfling));
    let s = gain_life(&s, P0);
    assert_eq!(pt(&s, halfling), (5, 5));
    // Equip {2}: the next creature has the ability instead.
    let cub = bf(&s, P0, &BEAR_CUB);
    let s =
        settle(&use_ability(&s, P0, &FIELD_TESTED_FRYING_PAN, "Equip", vec![obj(cub)]).unwrap());
    let s = gain_life(&s, P0);
    assert_eq!((pt(&s, halfling), pt(&s, cub)), ((5, 5), (4, 4)));
}

/// Field-Tested Frying Pan's ruling: if more than one Halfling is created,
/// it becomes attached to one of them.
#[test]
fn field_tested_frying_pan_with_doubled_tokens_is_attached_to_one() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[FIELD_TESTED_FRYING_PAN])
        .battlefield(P0, &[PARALLEL_LIVES])
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &FIELD_TESTED_FRYING_PAN,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(tokens(&s, P0, "Food").len(), 2);
    let halflings = tokens(&s, P0, "Halfling");
    assert_eq!(halflings.len(), 2);
    let s = settle(&choose(&s, P0, vec![halflings[1]]));
    let pan = bf(&s, P0, &FIELD_TESTED_FRYING_PAN);
    assert_eq!(s.object(pan).unwrap().attached_to, Some(halflings[1]));
}

/// The Gaffer: one card at the beginning of each end step if you gained 3 or
/// more life this turn; 2 isn't enough, and life lost doesn't matter.
#[test]
fn the_gaffer_draws_one_card_after_gaining_three_life() {
    let game = |n: i32, active: PlayerId| {
        let s = Scenario::new()
            .turn(2)
            .active_player(active)
            .battlefield(P0, &[THE_GAFFER])
            .card_in_hand(active, gain(n))
            .card_in_hand(P0, gain(n))
            .unknown_library(P0, 3)
            .unknown_library(P1, 3)
            .build();
        let s = if active == P0 {
            s
        } else {
            act(&s, GameAction::pass(P1))
        };
        let hand = s.player(P0).hand.len();
        let s = gain_life(&s, P0);
        let s = through_end_step(&s);
        s.player(P0).hand.len() + 1 - hand
    };
    assert_eq!(game(3, P0), 1);
    assert_eq!(game(7, P0), 1, "just one card");
    assert_eq!(game(2, P0), 0);
    assert_eq!(game(3, P1), 1, "each end step");
}

fn gilraen_exiles(target: &OracleId) -> GameState {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[GILRAEN_DUNEDAIN_PROTECTOR, BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .permanent(P0, cards::token(&cards::token_ids::HALFLING).unwrap())
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let what = bf(&s, P0, target);
    resolve_top(
        &use_ability(
            &s,
            P0,
            &GILRAEN_DUNEDAIN_PROTECTOR,
            "Exile another",
            vec![obj(what)],
        )
        .unwrap(),
    )
}

/// Gilraen, Dúnedain Protector: returned at once, the card has no counters,
/// and nothing comes back at the end step.
#[test]
fn gilraen_dunedain_protector_returns_the_card_at_once() {
    let s = option(&gilraen_exiles(&BEAR_CUB), P0, 1);
    let cub = bf(&s, P0, &BEAR_CUB);
    assert_eq!(pt(&s, cub), (2, 2), "a new object");
    assert!(!s.has_keyword(cub, Keyword::Lifelink));
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
    assert!(s.stack.is_empty() && s.find_on_battlefield(P0, &BEAR_CUB) == Some(cub));
}

/// Gilraen, Dúnedain Protector: "If you don't", it returns at the next end
/// step with a vigilance counter and a lifelink counter.
#[test]
fn gilraen_dunedain_protector_returns_it_later_with_counters() {
    let s = option(&gilraen_exiles(&BEAR_CUB), P0, 0);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    let s = through_end_step(&s);
    let cub = bf(&s, P0, &BEAR_CUB);
    assert_eq!(pt(&s, cub), (2, 2));
    assert!(s.has_keyword(cub, Keyword::Vigilance) && s.has_keyword(cub, Keyword::Lifelink));
    assert_eq!(
        s.object(cub)
            .unwrap()
            .counter(&CounterKind::Named("vigilance".into())),
        1
    );
}

/// Gilraen, Dúnedain Protector: not herself, nor an opponent's creature; a
/// token ceases to exist.
#[test]
fn gilraen_dunedain_protector_targets_and_tokens() {
    let mut s = gilraen_exiles(&cards::token_ids::HALFLING);
    if s.pending.is_some() {
        s = option(&s, P0, 0);
    }
    let s = through_end_step(&s);
    assert!(tokens(&s, P0, "Halfling").is_empty());
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[GILRAEN_DUNEDAIN_PROTECTOR])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    for bad in [
        bf(&s, P0, &GILRAEN_DUNEDAIN_PROTECTOR),
        bf(&s, P1, &GRIZZLY_BEARS),
    ] {
        let r = use_ability(
            &s,
            P0,
            &GILRAEN_DUNEDAIN_PROTECTOR,
            "Exile another",
            vec![obj(bad)],
        );
        assert!(r.is_err());
    }
}

/// Grey Host Reinforcements: "Exile target player's graveyard. Put a number
/// of +1/+1 counters on this creature equal to the number of creature cards
/// exiled this way." Ward {3}.
#[test]
fn grey_host_reinforcements_counts_the_creature_cards_it_exiles() {
    let s = plenty(plenty(Scenario::new(), P0), P1)
        .hand(P0, &[GREY_HOST_REINFORCEMENTS])
        .hand(P1, &[LIGHTNING_BOLT])
        .graveyard(P0, &[BEAR_CUB])
        .graveyard(P1, &[GRIZZLY_BEARS, SHOCK, ORNITHOPTER])
        .exile(P1, &[SAVANNAH_LIONS])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GREY_HOST_REINFORCEMENTS,
        vec![],
        Payment::from_pool(),
    ));
    let s = settle(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    let host = bf(&s, P0, &GREY_HOST_REINFORCEMENTS);
    assert_eq!(plus_ones(&s, host), 2);
    assert!(s.player(P1).graveyard.is_empty());
    assert_eq!(s.player(P0).graveyard.len(), 1);
    // Ward {3}: the opponent is asked to pay.
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![obj(host)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = settle(&pay(&s, P1, None));
    assert!(s.object(host).is_some_and(|o| o.damage == 0));
}

/// Gwaihir, Greatest of the Eagles: gives an attacker flying, and makes a
/// Bird that does the same after a turn you gained 3 life.
#[test]
fn gwaihir_greatest_of_the_eagles_gives_flying_and_makes_birds() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[GWAIHIR_GREATEST_OF_THE_EAGLES, BEAR_CUB, SAVANNAH_LIONS],
        )
        .card_in_hand(P0, gain(3))
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let gwaihir = bf(&s, P0, &GWAIHIR_GREATEST_OF_THE_EAGLES);
    let cub = bf(&s, P0, &BEAR_CUB);
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let s = attack(&s, P0, &[gwaihir, cub], P1);
    let not_attacking = GameAction::ChooseTargets {
        player: P0,
        targets: vec![obj(lions)],
    };
    assert!(apply(&s, not_attacking, &ApplyFlags::NONE).is_err());
    let s = settle(&choose_targets(&s, P0, vec![obj(cub)]));
    assert!(s.has_keyword(cub, Keyword::Flying));
    let s = through_end_step(&gain_life(&s, P0));
    let birds = tokens(&s, P0, "Bird");
    assert_eq!(birds.len(), 1);
    assert_eq!(pt(&s, birds[0]), (3, 3));
    assert!(s.has_keyword(birds[0], Keyword::Flying));
    // The token's own trigger, on your next turn; no life gained on the
    // opponent's turn, no second Bird.
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert_eq!(tokens(&s, P0, "Bird").len(), 1);
    let s = attack(&s, P0, &[birds[0], lions], P1);
    let s = settle(&choose_targets(&s, P0, vec![obj(lions)]));
    assert!(s.has_keyword(lions, Keyword::Flying));
}

/// Lossarnach Captain: its own entering, and another Human's (the token made
/// at your upkeep included), taps an opponent's creature.
#[test]
fn lossarnach_captain_taps_when_it_or_a_human_enters() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[LOSSARNACH_CAPTAIN])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let (cub, theirs) = (bf(&s, P0, &BEAR_CUB), bf(&s, P1, &GRIZZLY_BEARS));
    let s = resolve_top(&cast(
        &s,
        P0,
        &LOSSARNACH_CAPTAIN,
        vec![],
        Payment::from_pool(),
    ));
    let mine = GameAction::ChooseTargets {
        player: P0,
        targets: vec![obj(cub)],
    };
    assert!(apply(&s, mine, &ApplyFlags::NONE).is_err());
    let s = settle(&choose_targets(&s, P0, vec![obj(theirs)]));
    assert!(s.object(theirs).unwrap().tapped);
    assert!(s.has_keyword(bf(&s, P0, &LOSSARNACH_CAPTAIN), Keyword::FirstStrike));

    let s = at_upkeep_of(
        Scenario::new()
            .battlefield(P0, &[LOSSARNACH_CAPTAIN])
            .battlefield(P1, &[GRIZZLY_BEARS]),
        P0,
    );
    let theirs = bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&s);
    assert_eq!(tokens(&s, P0, "Human Soldier").len(), 1);
    let s = settle(&choose_targets(&s, P0, vec![obj(theirs)]));
    assert!(s.object(theirs).unwrap().tapped);
}

/// Of Herbs and Stewed Rabbit, chapter by chapter: chapter I with a target,
/// then a card and a Food, then a Halfling for each Food you control.
#[test]
fn of_herbs_and_stewed_rabbit_tells_its_three_chapters() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[OF_HERBS_AND_STEWED_RABBIT])
        .battlefield(P0, &[BEAR_CUB])
        .permanent(P0, food())
        .permanent(P1, food())
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &OF_HERBS_AND_STEWED_RABBIT,
        vec![],
        Payment::from_pool(),
    ));
    let s = settle(&choose_targets(&s, P0, vec![obj(cub)]));
    assert_eq!((plus_ones(&s, cub), tokens(&s, P0, "Food").len()), (1, 2));
    let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
    let hand = s.player(P0).hand.len();
    let s = settle(&s);
    assert_eq!(s.player(P0).hand.len(), hand + 1);
    assert_eq!(tokens(&s, P0, "Food").len(), 3);
    let s = settle(&advance_until(&s, |s| {
        s.turn.number == 5 && !s.stack.is_empty()
    }));
    assert_eq!(tokens(&s, P0, "Halfling").len(), 3);
    assert!(
        s.find_on_battlefield(P0, &OF_HERBS_AND_STEWED_RABBIT)
            .is_none()
    );
}

/// Of Herbs and Stewed Rabbit's ruling: chapter I may have no target and
/// still make the Food, but with its only target gone it does nothing.
#[test]
fn of_herbs_and_stewed_rabbit_chapter_one_with_and_without_a_target() {
    let start = || {
        let s = plenty(plenty(Scenario::new(), P0), P1)
            .hand(P0, &[OF_HERBS_AND_STEWED_RABBIT])
            .hand(P1, &[LIGHTNING_BOLT])
            .battlefield(P0, &[BEAR_CUB])
            .build();
        resolve_top(&cast(
            &s,
            P0,
            &OF_HERBS_AND_STEWED_RABBIT,
            vec![],
            Payment::from_pool(),
        ))
    };
    let s = settle(&choose_targets(&start(), P0, vec![]));
    assert_eq!(tokens(&s, P0, "Food").len(), 1);
    let s = start();
    let cub = bf(&s, P0, &BEAR_CUB);
    let s = choose_targets(&s, P0, vec![obj(cub)]);
    let s = act(&s, GameAction::pass(P0));
    let s = settle(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![obj(cub)],
        Payment::from_pool(),
    ));
    assert!(tokens(&s, P0, "Food").is_empty());
}
