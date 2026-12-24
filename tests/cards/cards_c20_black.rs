//! Behaviour tests for the black Commander 2020 (C20) cards: each test
//! casts, activates, triggers or attacks with the card and checks the result
//! against its oracle text and rulings.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .and_then(|o| o.counters.get(&CounterKind::PlusOnePlusOne).copied())
        .unwrap_or(0)
}

/// The position with more mana in both pools and these cards in player 0's
/// hand.
fn more(s: &GameState, hand: &[OracleId]) -> GameState {
    plenty(Scenario::new().hand(P0, hand), P0).add_to(s)
}

// ----- Boneyard Mycodrax -----

#[test]
fn boneyard_mycodrax_counts_other_creature_cards_in_your_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[BONEYARD_MYCODRAX])
        .graveyard(P0, &[GRIZZLY_BEARS, HILL_GIANT, SHOCK])
        .graveyard(P1, &[SERRA_ANGEL])
        .build();
    assert_eq!(pt(&s, bf(&s, P0, &BONEYARD_MYCODRAX)), (2, 2));
}

/// The rulings: the ability works in the graveyard, not counting the card
/// itself, and scavenge uses its power as it last existed there.
#[test]
fn boneyard_mycodrax_scavenges_its_power_in_the_graveyard() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .hand(P0, &[HILL_GIANT])
            .permanent(P0, discarder())
            .graveyard(P0, &[BONEYARD_MYCODRAX, HILL_GIANT, SERRA_ANGEL, SHOCK]),
        P0,
    )
    .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let card = s.find_in_graveyard(P0, &BONEYARD_MYCODRAX).unwrap();
    assert_eq!(s.power(card), Some(2));
    let i = ability_index(&s, card, "Scavenge");
    let s = activate(&s, P0, card, i, vec![obj(bears)], Payment::from_pool()).unwrap();
    assert!(s.find_in_graveyard(P0, &BONEYARD_MYCODRAX).is_none());
    // A creature card put there in response changes nothing.
    let giant = s.find_in_hand(P0, &HILL_GIANT).unwrap();
    let s = resolve_top(&discard_for_life(&s, giant));
    assert_eq!(plus_counters(&s, bears), 2);
}

// ----- Daring Fiendbonder -----

#[test]
fn daring_fiendbonder_must_attack_and_has_haste() {
    let s = plenty(Scenario::new().hand(P0, &[DARING_FIENDBONDER]), P0).build();
    let s = play(&s, P0, &DARING_FIENDBONDER, vec![]);
    let s = at_declare_attackers(&s);
    assert!(try_declare_attack(&s, P0, &[], P1).is_err());
    let it = bf(&s, P0, &DARING_FIENDBONDER);
    assert!(try_declare_attack(&s, P0, &[it], P1).is_ok());
}

#[test]
fn daring_fiendbonder_gives_an_indestructible_counter_from_the_graveyard() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[DARING_FIENDBONDER, GRIZZLY_BEARS])
            .graveyard(P0, &[DARING_FIENDBONDER]),
        P0,
    )
    .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let card = s.find_in_graveyard(P0, &DARING_FIENDBONDER).unwrap();
    let i = ability_index(&s, card, "Exile this card");
    let go = |s: &GameState, from| activate(s, P0, from, i, vec![obj(bears)], Payment::from_pool());
    // Not from the battlefield, and only as a sorcery.
    assert!(go(&s, bf(&s, P0, &DARING_FIENDBONDER)).is_err());
    let combat = at_declare_attackers(&s);
    let combat = attack(&combat, P0, &[bf(&s, P0, &DARING_FIENDBONDER)], P1);
    assert!(go(&more(&combat, &[]), card).is_err());
    let s = resolve_top(&go(&s, card).unwrap());
    assert!(s.has_keyword(bears, Keyword::Indestructible));
    let s = advance_until(&s, |s| {
        s.pending.is_some() && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(s.has_keyword(bears, Keyword::Indestructible));
    exiled(&s, &DARING_FIENDBONDER);
}

// ----- Deadly Rollick -----

#[test]
fn deadly_rollick_exiles_a_creature() {
    let s = plenty(
        Scenario::new()
            .battlefield(P1, &[SERRA_ANGEL])
            .hand(P0, &[DEADLY_ROLLICK]),
        P0,
    )
    .build();
    let target = vec![obj(bf(&s, P1, &SERRA_ANGEL))];
    let printed_free = Payment {
        alternative: Some(AlternativeCost::Printed),
        ..Payment::default()
    };
    // 903.3: nobody has a commander here.
    assert!(try_cast(&s, P0, &DEADLY_ROLLICK, target.clone(), printed_free).is_err());
    let s = play(&s, P0, &DEADLY_ROLLICK, target);
    exiled(&s, &SERRA_ANGEL);
}

// ----- Dredge the Mire -----

#[test]
fn dredge_the_mire_takes_the_creature_card_the_opponent_chooses() {
    let s = |theirs: &[OracleId]| {
        let s = plenty(
            Scenario::new()
                .graveyard(P0, &[SERRA_ANGEL])
                .graveyard(P1, theirs)
                .hand(P0, &[DREDGE_THE_MIRE]),
            P0,
        )
        .build();
        play(&s, P0, &DREDGE_THE_MIRE, vec![])
    };
    let chosen = s(&[GRIZZLY_BEARS, HILL_GIANT, SHOCK]);
    let pick = |player, id| GameAction::ChooseObjects {
        player,
        objects: vec![id],
    };
    let card = |c| chosen.find_in_graveyard(P1, &c).unwrap();
    let refused = |a| apply(&chosen, a, &ApplyFlags::NONE).is_err();
    assert!(refused(pick(P0, card(HILL_GIANT))));
    assert!(refused(pick(P1, card(SHOCK))));
    assert!(refused(GameAction::ChooseObjects {
        player: P1,
        objects: vec![]
    }));
    let after = act(&chosen, pick(P1, card(GRIZZLY_BEARS)));
    assert!(after.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(after.find_in_graveyard(P1, &HILL_GIANT).is_some());
    let none = s(&[SHOCK]);
    assert!(none.pending.is_none());
    assert_eq!(none.permanents().count(), 0);
}

// ----- Nikara, Lair Scavenger -----

#[test]
fn nikara_draws_when_a_creature_with_counters_leaves() {
    let start = plenty(
        Scenario::new()
            .battlefield(P0, &[NIKARA_LAIR_SCAVENGER, GRIZZLY_BEARS, HILL_GIANT])
            .battlefield(P1, &[SERRA_ANGEL])
            .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 2)
            .counters(P1, &SERRA_ANGEL, CounterKind::PlusOnePlusOne, 1)
            .hand(P0, &[UNSUMMON])
            .unknown_library(P0, 5),
        P0,
    )
    .build();
    assert!(start.has_keyword(bf(&start, P0, &NIKARA_LAIR_SCAVENGER), Keyword::Menace));
    let bounce = |p, card| {
        let target = vec![obj(bf(&start, p, &card))];
        resolve_stack(&play(&start, P0, &UNSUMMON, target))
    };
    // Leaving, not only dying; one card however many counters.
    let s = bounce(P0, GRIZZLY_BEARS);
    assert_eq!((s.player(P0).life, s.player(P0).hand.len()), (19, 2));
    for (p, card) in [(P0, HILL_GIANT), (P1, SERRA_ANGEL)] {
        let s = bounce(p, card);
        assert_eq!(s.player(P0).life, 20);
    }
}

/// The ruling: it triggers for a creature leaving at the same time; and "you
/// draw" is mandatory.
#[test]
fn nikara_leaving_with_the_creature_still_triggers() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[NIKARA_LAIR_SCAVENGER, GRIZZLY_BEARS])
            .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
            .counters(P0, &NIKARA_LAIR_SCAVENGER, CounterKind::PlusOnePlusOne, 1)
            .hand(P0, &[WRATH_OF_GOD])
            .unknown_library(P0, 5),
        P0,
    )
    .build();
    let s = resolve_stack(&play(&s, P0, &WRATH_OF_GOD, vec![]));
    assert_eq!((s.player(P0).life, s.player(P0).hand.len()), (19, 1));
}

// ----- Species Specialist -----

#[test]
fn species_specialist_draws_when_the_chosen_type_dies() {
    let s = plenty(
        Scenario::new()
            .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
            .hand(P0, &[SPECIES_SPECIALIST, LIGHTNING_BOLT, LIGHTNING_BOLT])
            .unknown_library(P0, 5),
        P0,
    )
    .build();
    let s = play(&s, P0, &SPECIES_SPECIALIST, vec![]);
    let s = name(&s, P0, "Bear");
    let bolt = |s: &GameState, card| play(s, P0, &LIGHTNING_BOLT, vec![obj(bf(s, P1, &card))]);
    let s = bolt(&s, HILL_GIANT);
    assert!(s.stack.is_empty());
    let s = resolve_top(&bolt(&s, GRIZZLY_BEARS));
    let hand = s.player(P0).hand.len();
    assert_eq!(option(&s, P0, 0).player(P0).hand.len(), hand);
    assert_eq!(option(&s, P0, 1).player(P0).hand.len(), hand + 1);
}

/// The rulings: it sees itself die, and creatures dying with it.
#[test]
fn species_specialist_dying_with_others_of_the_type() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[TITAN_HUNTER])
            .hand(P0, &[SPECIES_SPECIALIST, WRATH_OF_GOD])
            .unknown_library(P0, 5),
        P0,
    )
    .build();
    let s = play(&s, P0, &SPECIES_SPECIALIST, vec![]);
    let s = name(&s, P0, "Warrior");
    let s = play(&s, P0, &WRATH_OF_GOD, vec![]);
    assert_eq!(s.stack.len(), 2);
}

// ----- Titan Hunter -----

#[test]
fn titan_hunter_punishes_each_player_when_nothing_died() {
    let s = Scenario::new()
        .battlefield(P0, &[TITAN_HUNTER])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let end = |s: &GameState, turn| {
        let s = advance_until(s, |s| s.turn.number == turn && s.turn.step == Step::End);
        resolve_stack(&s)
    };
    let s = end(&s, 1);
    assert_eq!((s.player(P0).life, s.player(P1).life), (16, 20));
    let s = end(&s, 2);
    assert_eq!((s.player(P0).life, s.player(P1).life), (16, 16));
}

/// The rulings: a creature dying during the turn, or with the ability on
/// the stack, stops it; the Hunter can be the one sacrificed.
#[test]
fn titan_hunter_sacrifices_to_gain_life_and_stop_itself() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[TITAN_HUNTER, GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT]),
        P0,
    )
    .build();
    let [hunter, bears] = [TITAN_HUNTER, GRIZZLY_BEARS].map(|c| bf(&s, P0, &c));
    let i = ability_index(&s, hunter, "Sacrifice a creature");
    let feed = |s: &GameState, id| activate(s, P0, hunter, i, vec![], sacrificing(id));
    assert!(feed(&s, bf(&s, P1, &HILL_GIANT)).is_err());
    assert_eq!(resolve_top(&feed(&s, hunter).unwrap()).player(P0).life, 24);
    let fed = resolve_top(&feed(&s, bears).unwrap());
    let end = advance_until(&fed, |s| s.turn.step == Step::End);
    assert!(end.stack.is_empty());
    // With the trigger on the stack.
    let end = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!(end.stack.len(), 1);
    let s = resolve_stack(&feed(&more(&end, &[]), bears).unwrap());
    assert_eq!(s.player(P0).life, 24);
}

// ----- Parasitic Impetus -----

#[test]
fn parasitic_impetus_drains_the_attackers_controller() {
    for controller in [P0, P1] {
        let s = plenty(
            Scenario::new()
                .battlefield(controller, &[HILL_GIANT])
                .hand(P0, &[PARASITIC_IMPETUS])
                .unknown_library(P0, 3)
                .unknown_library(P1, 3)
                .life(P0, 10)
                .life(P1, 10),
            P0,
        )
        .build();
        let giant = bf(&s, controller, &HILL_GIANT);
        let s = play(&s, P0, &PARASITIC_IMPETUS, vec![obj(giant)]);
        assert_eq!((s.power(giant), s.toughness(giant)), (Some(5), Some(5)));
        assert_eq!(s.goaders(giant), vec![P0]);
        let s = advance_until(&s, |s| {
            s.turn.active_player == controller
                && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        });
        let other = if controller == P0 { P1 } else { P0 };
        let s = resolve_top(&attack(&s, controller, &[giant], other));
        // Your own creature: you lose 2 and gain 2 (the ruling).
        let lives = if controller == P0 { (10, 10) } else { (12, 8) };
        assert_eq!((s.player(P0).life, s.player(P1).life), lives);
    }
}

/// The ruling: at 0 life between the loss and the gain, you don't lose.
#[test]
fn parasitic_impetus_at_two_life_doesnt_kill_you() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[HILL_GIANT])
            .hand(P0, &[PARASITIC_IMPETUS])
            .life(P0, 2),
        P0,
    )
    .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = play(&s, P0, &PARASITIC_IMPETUS, vec![obj(giant)]);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = resolve_top(&attack(&s, P0, &[giant], P1));
    assert_eq!(s.player(P0).life, 2);
    assert_eq!(s.player(P0).status, PlayerStatus::InGame);
}

// ----- Netherborn Altar -----

/// The rulings: without a commander in the command zone it only makes you
/// lose life: 3 for each soul counter there is as it resolves, or was as it
/// left the battlefield.
#[test]
fn netherborn_altar_costs_three_life_for_each_soul_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[NETHERBORN_ALTAR])
        .counters(P0, &NETHERBORN_ALTAR, CounterKind::Named("soul".into()), 1)
        .hand(P1, &[SHATTER]);
    let s = plenty(s, P1).build();
    let id = bf(&s, P0, &NETHERBORN_ALTAR);
    let used = activate(&s, P0, id, 0, vec![], Payment::default()).unwrap();
    assert!(used.object(id).unwrap().tapped);
    let after = resolve_top(&used);
    assert_eq!(
        (after.player(P0).life, after.player(P0).hand.len()),
        (14, 0)
    );

    let s = act(&used, GameAction::pass(P0));
    let s = play(&s, P1, &SHATTER, vec![obj(id)]);
    assert!(s.find_in_graveyard(P0, &NETHERBORN_ALTAR).is_some());
    assert_eq!(resolve_top(&s).player(P0).life, 14);
}

/// The ruling: of two commanders in the command zone, one of your choice;
/// not an opponent's.
#[test]
fn netherborn_altar_puts_one_of_your_commanders_into_your_hand() {
    let creature =
        |name: &str| CardDefinition::creature(OracleId::new(name), name, "{2}", &["Human"], 2, 2);
    let s = Scenario::new()
        .permanent(P0, with_commanders(&NETHERBORN_ALTAR))
        .card_in_command_zone(P0, creature("One"))
        .card_in_command_zone(P0, creature("Two"))
        .card_in_command_zone(P1, creature("Theirs"))
        .build();
    let named = |name: &str| {
        let mut zone = s.command.iter().copied();
        zone.find(|id| s.object(*id).unwrap().card.name == name)
            .unwrap()
    };
    let id = bf(&s, P0, &NETHERBORN_ALTAR);
    let asked = resolve_top(&activate(&s, P0, id, 0, vec![], Payment::default()).unwrap());
    let pick = |card| GameAction::ChooseObjects {
        player: P0,
        objects: vec![card],
    };
    assert!(apply(&asked, pick(named("Theirs")), &ApplyFlags::NONE).is_err());
    let s = act(&asked, pick(named("Two")));
    assert!(s.find_in_hand_named(P0, "Two").is_some());
    assert_eq!((s.command.len(), s.player(P0).life), (2, 17));
}

/// Mindleecher exiles the opponent's top card face down; its controller, and
/// only they, may look at it and play it, paying its cost, for as long as
/// it's exiled, with Mindleecher gone too.
#[test]
fn mindleecher_takes_the_top_card() {
    let sc = Scenario::new()
        .library(P1, &[SHOCK, FOREST])
        .hand(P0, &[MURDER]);
    let (s, id) = mutate_onto_bear(sc, &MINDLEECHER, &GRIZZLY_BEARS, true);
    let s = resolve_stack(&s);
    assert!(s.has_keyword(id, Keyword::Flying));
    let taken = s.exile[0];
    assert!(s.object(taken).unwrap().face_down);
    assert_eq!(s.player(P1).library.len(), 1);
    let s = resolve_stack(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(id)],
        Payment::from_pool(),
    ));
    let targets = || vec![Target::Player(P1)];
    assert!(cast_from(&s, P0, taken, targets(), free()).is_err());
    let s = cast_from(&s, P0, taken, targets(), Payment::from_pool()).unwrap();
    assert_eq!(resolve_stack(&s).player(P1).life, 18);
}
