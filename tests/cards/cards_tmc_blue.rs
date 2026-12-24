//! Behaviour tests for the blue Teenage Mutant Ninja Turtles Eternal (TMC)
//! cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// "{0}: Each player draws N cards" on an instant.
fn draw_for(player: PlayerRef, n: i32) -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-draw"), "Test Draw", "{0}").spell(
        vec![],
        Effect::DrawCards {
            player,
            count: Amount::Fixed(n),
        },
    )
}

fn play_test_card(s: &GameState, name: &str, targets: Vec<Target>) -> GameState {
    let card = s.find_in_hand_named(P0, name).unwrap();
    resolve_top(&cast_from(s, P0, card, targets, Payment::from_pool()).unwrap())
}

/// Baxter: entering and attacking, creatures with a counter of any kind fly
/// until end of turn, and only those; each card drawn is a +1/+1 counter.
#[test]
fn baxter_gives_flying_to_creatures_with_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[BEAR_CUB])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::Named("oil".into()), 1)
        .counters(P1, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .hand(P0, &[BAXTER_FLY_IN_THE_OINTMENT])
        .card_in_hand(P0, draw_for(PlayerRef::Controller, 2))
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&play(&s, P0, &BAXTER_FLY_IN_THE_OINTMENT, vec![]));
    let baxter = bf(&s, P0, &BAXTER_FLY_IN_THE_OINTMENT);
    let flies = |id| s.has_keyword(id, Keyword::Flying);
    assert!(flies(bf(&s, P0, &GRIZZLY_BEARS)));
    assert!(!flies(bf(&s, P0, &HILL_GIANT)));
    assert!(!flies(bf(&s, P1, &BEAR_CUB)));
    assert!(!flies(baxter));
    let s = play_test_card(&s, "Test Draw", vec![]);
    assert_eq!(s.stack.len(), 2, "once for each card");
    let s = resolve_stack(&s);
    assert_eq!(counters(&s, baxter), 2);
}

#[test]
fn baxter_triggers_as_it_attacks() {
    let s = Scenario::new()
        .battlefield(P0, &[BAXTER_FLY_IN_THE_OINTMENT])
        .counters(
            P0,
            &BAXTER_FLY_IN_THE_OINTMENT,
            CounterKind::PlusOnePlusOne,
            1,
        )
        .step(Step::DeclareAttackers)
        .build();
    let baxter = bf(&s, P0, &BAXTER_FLY_IN_THE_OINTMENT);
    let s = resolve_top(&attack(&s, P0, &[baxter], P1));
    assert!(s.has_keyword(baxter, Keyword::Flying));
}

/// Here Comes a New Hero!: X cards for the player and a copy of a creature
/// with mana value X or less, if one is chosen.
#[test]
fn here_comes_a_new_hero_draws_and_copies() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[HERE_COMES_A_NEW_HERO])
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Blue, 5)
        .build();
    let (bears, giant) = (bf(&s, P1, &GRIZZLY_BEARS), bf(&s, P1, &HILL_GIANT));
    let card = s.find_in_hand(P0, &HERE_COMES_A_NEW_HERO).unwrap();
    let cast_it = |creature: Vec<Target>| {
        let mut targets = vec![Target::Player(P1)];
        targets.extend(creature);
        apply(
            &s,
            GameAction::cast(P0, card)
                .targets(targets)
                .x(2)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(cast_it(vec![Target::Object(giant)]).is_err(), "MV 4 > 2");
    let copied = resolve_top(&cast_it(vec![Target::Object(bears)]).unwrap());
    assert_eq!(copied.player(P1).hand.len(), 2);
    assert_eq!(pt(&copied, bf(&copied, P0, &GRIZZLY_BEARS)), (2, 2));
    let alone = resolve_top(&cast_it(vec![]).unwrap());
    assert_eq!(alone.player(P1).hand.len(), 2);
    assert!(alone.permanents_controlled_by(P0).is_empty());
}

fn irma_at_combat() -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[IRMA_PART_TIME_MUTANT, SERRA_ANGEL])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    advance_until(&s, |s| s.pending.is_some())
}

/// Irma: becomes the Angel, still named Irma, with her ability and a
/// counter, for good: next turn she may do it again.
#[test]
fn irma_becomes_a_copy_and_keeps_her_name_and_ability() {
    let s = irma_at_combat();
    let (irma, angel) = (bf(&s, P0, &IRMA_PART_TIME_MUTANT), bf(&s, P0, &SERRA_ANGEL));
    let itself = GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(irma)],
    };
    assert!(apply(&s, itself, &ApplyFlags::NONE).is_err());
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert_eq!(pt(&s, irma), (5, 5));
    assert!(s.has_keyword(irma, Keyword::Flying));
    assert_eq!(
        s.characteristics(irma).unwrap().name,
        "Irma, Part-Time Mutant"
    );
    assert!(
        !s.characteristics(irma).unwrap().is_legendary(),
        "a copy of the Angel"
    );
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    assert_eq!(s.turn.number, 3);
    assert_eq!(pt(&s, irma), (5, 5));
    let s = resolve_top(&choose_targets(&s, P0, vec![]));
    assert_eq!(pt(&s, irma), (6, 6), "a counter even with no target");
}

/// Irma (ruling): with her target gone, nothing happens, the counter
/// included.
#[test]
fn irma_does_nothing_if_her_target_is_gone() {
    let s = irma_at_combat();
    let irma = bf(&s, P0, &IRMA_PART_TIME_MUTANT);
    let angel = Target::Object(bf(&s, P0, &SERRA_ANGEL));
    let mut s = choose_targets(&s, P0, vec![angel]);
    for _ in 0..2 {
        let mountain = s
            .permanents()
            .find(|o| o.card.name == "Mountain" && !o.tapped)
            .unwrap()
            .id;
        s = resolve_top(&cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![angel],
            Payment::tap(&[mountain]),
        ));
    }
    let s = resolve_stack(&s);
    assert_eq!(pt(&s, irma), (1, 1));
}

/// Krang: a draw makes abilities of permanents you control trigger twice,
/// his own among them, whoever draws; an opponent's trigger once.
#[test]
fn krang_doubles_your_draw_triggers() {
    let s = Scenario::new()
        .battlefield(P0, &[KRANG_THE_ALL_POWERFUL, BAXTER_FLY_IN_THE_OINTMENT])
        .battlefield(P1, &[BAXTER_FLY_IN_THE_OINTMENT])
        .card_in_hand(P0, draw_for(PlayerRef::EachPlayer, 1))
        .card_in_hand(P0, draw_for(PlayerRef::EachPlayer, 1))
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let krang = bf(&s, P0, &KRANG_THE_ALL_POWERFUL);
    let (mine, theirs) = (
        bf(&s, P0, &BAXTER_FLY_IN_THE_OINTMENT),
        bf(&s, P1, &BAXTER_FLY_IN_THE_OINTMENT),
    );
    let s = resolve_stack(&play_test_card(&s, "Test Draw", vec![]));
    assert_eq!(counters(&s, mine), 2);
    assert_eq!(counters(&s, theirs), 1);
    assert_eq!(counters(&s, krang), 0, "only the second card");
    let s = resolve_stack(&play_test_card(&s, "Test Draw", vec![]));
    assert_eq!(counters(&s, mine), 4);
    assert_eq!(counters(&s, krang), 4, "twice for each player");
}

/// Krang: a trigger that isn't about a draw isn't doubled.
#[test]
fn krang_leaves_other_triggers_alone() {
    let s = Scenario::new()
        .battlefield(P0, &[KRANG_THE_ALL_POWERFUL, BAXTER_FLY_IN_THE_OINTMENT])
        .step(Step::DeclareAttackers)
        .build();
    let baxter = bf(&s, P0, &BAXTER_FLY_IN_THE_OINTMENT);
    assert_eq!(attack(&s, P0, &[baxter], P1).stack.len(), 1);
}

/// Ray Fillet: evolves for a bigger creature, and draws for each creature
/// with a counter that connects.
#[test]
fn ray_fillet_evolves_and_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[RAY_FILLET_WAVE_WARRIOR])
        .hand(P0, &[GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Green, 2)
        .build();
    let ray = bf(&s, P0, &RAY_FILLET_WAVE_WARRIOR);
    let s = resolve_top(&play(&s, P0, &GRIZZLY_BEARS, vec![]));
    assert_eq!(pt(&s, ray), (1, 3));

    let s = Scenario::new()
        .battlefield(P0, &[RAY_FILLET_WAVE_WARRIOR, GRIZZLY_BEARS, HILL_GIANT])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::Named("oil".into()), 1)
        .unknown_library(P0, 5)
        .step(Step::DeclareAttackers)
        .build();
    let attackers = [bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &HILL_GIANT)];
    let s = attack(&s, P0, &attackers, P1);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 15);
    assert_eq!(s.player(P0).hand.len(), 1, "only the Bears' damage");
}

/// April O'Neil, Human Element: any player's artifact, instant or sorcery
/// spell; you get the Mutagen, before the spell resolves.
#[test]
fn april_oneil_human_element_makes_mutagen() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[APRIL_ONEIL_HUMAN_ELEMENT])
        .hand(P1, &[SOL_RING, LIGHTNING_BOLT, GRIZZLY_BEARS])
        .mana(P1, ManaType::Red, 2)
        .mana(P1, ManaType::Green, 2)
        .build();
    let ring = Payment::from_pool();
    let bears = cast(&s, P1, &GRIZZLY_BEARS, vec![], ring.clone());
    assert_eq!(bears.stack.len(), 1);
    let s = resolve_top(&cast(&s, P1, &SOL_RING, vec![], ring));
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_none());
    assert!(s.find_on_battlefield_named(P0, "Mutagen Token").is_some());
    let s = resolve_stack(&s);
    let bolt = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    assert_eq!(bolt.stack.len(), 2);
}

/// Containment Protocol: taps the creature, which stays tapped through its
/// controller's untap step.
#[test]
fn containment_protocol_keeps_a_creature_tapped() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[CONTAINMENT_PROTOCOL])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&play(
        &s,
        P0,
        &CONTAINMENT_PROTOCOL,
        vec![Target::Object(giant)],
    ));
    assert!(s.object(giant).unwrap().tapped);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain
    });
    assert!(s.object(giant).unwrap().tapped);
}

/// Donatello, Rad Scientist: up to three creatures of opponents, each tapped
/// with a stun counter.
#[test]
fn donatello_rad_scientist_stuns() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS, SERRA_ANGEL])
        .hand(P0, &[DONATELLO_RAD_SCIENTIST])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let (giant, bears, angel) = (
        bf(&s, P1, &HILL_GIANT),
        bf(&s, P1, &GRIZZLY_BEARS),
        bf(&s, P1, &SERRA_ANGEL),
    );
    let s = play(&s, P0, &DONATELLO_RAD_SCIENTIST, vec![]);
    let mine = GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(bf(&s, P0, &BEAR_CUB))],
    };
    assert!(apply(&s, mine, &ApplyFlags::NONE).is_err());
    let s = resolve_top(&choose_targets(
        &s,
        P0,
        vec![Target::Object(giant), Target::Object(bears)],
    ));
    for (id, stunned) in [(giant, true), (bears, true), (angel, false)] {
        let o = s.object(id).unwrap();
        assert_eq!(o.tapped, stunned);
        assert_eq!(
            o.counter(&CounterKind::Named("stun".into())),
            u32::from(stunned)
        );
    }
}

/// Donatello's Science Lesson: creatures and players are both "up to two".
#[test]
fn donatellos_science_lesson_taps_and_draws() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .hand(P0, &[DONATELLOS_SCIENCE_LESSON])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let (giant, bears) = (bf(&s, P1, &HILL_GIANT), bf(&s, P1, &GRIZZLY_BEARS));
    let go = |t| play(&s, P0, &DONATELLOS_SCIENCE_LESSON, t);
    let hands = |s: &GameState| (s.player(P0).hand.len(), s.player(P1).hand.len());
    let tapped = |s: &GameState| [giant, bears].map(|id| s.object(id).unwrap().tapped);
    let all = go(vec![
        Target::Object(giant),
        Target::Object(bears),
        Target::Player(P0),
        Target::Player(P1),
    ]);
    assert_eq!((hands(&all), tapped(&all)), ((1, 1), [true, true]));
    let some = go(vec![
        Target::Object(bears),
        Target::Unchosen,
        Target::Player(P0),
    ]);
    assert_eq!((hands(&some), tapped(&some)), ((1, 0), [false, true]));
    let draw = go(vec![Target::Unchosen, Target::Unchosen, Target::Player(P0)]);
    assert_eq!((hands(&draw), tapped(&draw)), ((1, 0), [false, false]));
}

/// Donnie & April: the target player draws two; another player returns an
/// artifact, instant or sorcery card of their own choice.
#[test]
fn donnie_and_april_choose_both() {
    let s = Scenario::new()
        .hand(P0, &[DONNIE_APRIL_ADORKABLE_DUO])
        .graveyard(P1, &[SOL_RING, LIGHTNING_BOLT, GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = play(&s, P0, &DONNIE_APRIL_ADORKABLE_DUO, vec![]);
    let s = option(&option(&s, P0, 0), P0, 1);
    let to = |a, b| GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Player(a), Target::Player(b)],
    };
    assert!(apply(&s, to(P1, P1), &ApplyFlags::NONE).is_err());
    let s = resolve_top(&act(&s, to(P0, P1)));
    assert_eq!(s.player(P0).hand.len(), 2);
    let pick = |player, card: &OracleId| GameAction::ChooseObjects {
        player,
        objects: vec![s.find_in_graveyard(P1, card).unwrap()],
    };
    assert!(apply(&s, pick(P0, &SOL_RING), &ApplyFlags::NONE).is_err());
    assert!(apply(&s, pick(P1, &GRIZZLY_BEARS), &ApplyFlags::NONE).is_err());
    let none = GameAction::ChooseObjects {
        player: P1,
        objects: vec![],
    };
    assert!(
        apply(&s, none, &ApplyFlags::NONE).is_err(),
        "they must return one"
    );
    let s = act(&s, pick(P1, &SOL_RING));
    assert!(s.find_in_hand(P1, &SOL_RING).is_some());
    assert!(s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
}

/// Utrom Monitor: {1} less for each artifact you control.
#[test]
fn utrom_monitor_has_affinity_for_artifacts() {
    let with = |mana| {
        let s = Scenario::new()
            .battlefield(P0, &[SOL_RING, SOL_RING, GRIZZLY_BEARS])
            .battlefield(P1, &[SOL_RING])
            .hand(P0, &[UTROM_MONITOR])
            .mana(P0, ManaType::Blue, mana)
            .build();
        try_cast(&s, P0, &UTROM_MONITOR, vec![], Payment::from_pool())
    };
    assert!(with(2).is_err());
    assert!(with(3).is_ok());
}

/// Donatello, the Brains: one Mutagen beside each creation of your tokens,
/// not one for each token, and none for an opponent's.
#[test]
fn donatello_adds_a_mutagen_to_your_tokens() {
    let s = plenty(plenty(Scenario::new(), P0), P1)
        .battlefield(P0, &[DONATELLO_THE_BRAINS])
        .hand(P0, &[RAISE_THE_ALARM])
        .hand(P1, &[RAISE_THE_ALARM])
        .build();
    let made = |s: &GameState| {
        let tokens = ObjectFilter::permanent().token(true);
        let mutagens = tokens.clone().subtype("Mutagen");
        [tokens, mutagens].map(|f| s.objects_matching(&f, P0, None).len())
    };
    let mine = play(&s, P0, &RAISE_THE_ALARM, vec![]);
    assert_eq!(made(&mine), [3, 1]);
    let theirs = play(&act(&s, GameAction::pass(P0)), P1, &RAISE_THE_ALARM, vec![]);
    assert_eq!(made(&theirs), [2, 0]);
}

/// April O'Neil, Live on the Scene: investigates for a Mutant, a Ninja or a
/// Turtle entering, once even for all three.
#[test]
fn april_oneil_investigates_turtles() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[APRIL_ONEIL_LIVE_ON_THE_SCENE])
            .hand(P0, &[DONATELLO_THE_BRAINS, GRIZZLY_BEARS]),
        P0,
    )
    .build();
    assert!(play(&s, P0, &GRIZZLY_BEARS, vec![]).stack.is_empty());
    let s = play(&s, P0, &DONATELLO_THE_BRAINS, vec![]);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let clues = ObjectFilter::permanent().subtype("Clue");
    assert_eq!(s.objects_matching(&clues, P0, None).len(), 1);
}
