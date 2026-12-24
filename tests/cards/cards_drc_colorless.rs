//! Aetherdrift Commander (DRC) colorless cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn drcc_named(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

/// Adaptive Omnitool: +1/+1 for each artifact you control, itself included;
/// the attack looks at six cards for an artifact.
#[test]
fn adaptive_omnitool_counts_artifacts_and_finds_one() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, SOL_RING])
        .battlefield(P1, &[SOL_RING])
        .attached(P0, &ADAPTIVE_OMNITOOL, P0, &GRIZZLY_BEARS)
        .library(
            P0,
            &[FOREST, FOREST, FOREST, FOREST, FOREST, SOL_RING, MIND_STONE],
        )
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(pt(&s, bears), (4, 4));
    let s = resolve_top(&attack(&to_declare_attackers(&s), P0, &[bears], P1));
    let stone = find_in_library(&s, P0, &MIND_STONE).unwrap();
    let ring = find_in_library(&s, P0, &SOL_RING).unwrap();
    let refused = |id| {
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![id],
            },
            &ApplyFlags::NONE,
        )
        .is_err()
    };
    assert!(refused(stone), "the seventh card");
    assert!(refused(find_in_library(&s, P0, &FOREST).unwrap()));
    let none = choose(&s, P0, vec![]);
    assert!(none.player(P0).hand.is_empty());
    let s = choose(&s, P0, vec![ring]);
    assert!(s.find_in_hand(P0, &SOL_RING).is_some());
    assert_eq!(s.player(P0).library.len(), 6);
    assert_eq!(s.player(P0).library[0], stone, "the rest on the bottom");
}

/// Aetherflux Conduit: {E} for the mana spent on each spell you cast.
#[test]
fn aetherflux_conduit_turns_mana_into_energy() {
    let s = Scenario::new()
        .battlefield(P0, &[AETHERFLUX_CONDUIT])
        .hand(P0, &[SERRA_ANGEL, ORNITHOPTER])
        .hand(P1, &[SHOCK])
        .mana(P0, ManaType::White, 5)
        .mana(P1, ManaType::Red, 1)
        .build();
    let s = cast(&s, P0, &SERRA_ANGEL, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).energy(), 5);
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "the opponent's spell");
    let s = resolve_stack(&s);
    let s = resolve_stack(&cast(&s, P0, &ORNITHOPTER, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).energy(), 5, "no mana was spent");
}

/// Aetherflux Conduit: {T}, fifty {E}: draw seven, then cast any number of
/// spells from your hand for free.
#[test]
fn aetherflux_conduit_draws_seven_and_casts_for_free() {
    let build = |energy| {
        let mut s = Scenario::new()
            .battlefield(P0, &[AETHERFLUX_CONDUIT])
            .hand(P0, &[SERRA_ANGEL])
            .library(
                P0,
                &[SHOCK, FOREST, FOREST, FOREST, FOREST, FOREST, GRIZZLY_BEARS],
            )
            .build();
        s.player_mut(P0).set_energy(energy);
        s
    };
    let id = |s: &GameState| bf(s, P0, &AETHERFLUX_CONDUIT);
    let s = build(49);
    let i = ability_index(&s, id(&s), "fifty");
    assert!(activate(&s, P0, id(&s), i, vec![], Payment::default()).is_err());
    let s = build(50);
    let s = resolve_top(&activate(&s, P0, id(&s), i, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).energy(), 0);
    assert_eq!(s.player(P0).hand.len(), 8);
    let s = try_cast(&s, P0, &SERRA_ANGEL, vec![], free()).unwrap();
    let s = try_cast(&s, P0, &SHOCK, vec![Target::Player(P1)], free()).unwrap();
    let s = option(&s, P0, 0);
    let s = resolve_stack(&s);
    assert_eq!(s.player(P1).life, 18);
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
}

/// Stridehangar Automaton: an extra Thopter with artifact tokens created
/// under your control (none with others), and Thopters get +1/+1.
#[test]
fn stridehangar_automaton_adds_a_thopter() {
    let s = Scenario::new()
        .battlefield(P0, &[STRIDEHANGAR_AUTOMATON])
        .hand(P0, &[SERVO_EXHIBITION, RAISE_THE_ALARM])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = play(&s, P0, &RAISE_THE_ALARM, vec![]);
    assert!(
        drcc_named(&s, P0, "Thopter Token").is_empty(),
        "not artifacts"
    );
    let s = play(&s, P0, &SERVO_EXHIBITION, vec![]);
    assert_eq!(drcc_named(&s, P0, "Servo Token").len(), 2);
    let thopters = drcc_named(&s, P0, "Thopter Token");
    assert_eq!(thopters.len(), 1, "one for the event");
    assert_eq!(pt(&s, thopters[0]), (2, 2));
    assert!(s.has_keyword(thopters[0], Keyword::Flying));
    let servo = drcc_named(&s, P0, "Servo Token")[0];
    assert_eq!(pt(&s, servo), (1, 1));
}

/// Stridehangar Automaton's ruling: with Anointed Procession, doubling after
/// it makes two Thopters, before it one.
#[test]
fn stridehangar_automaton_with_anointed_procession() {
    let s = Scenario::new()
        .battlefield(P0, &[STRIDEHANGAR_AUTOMATON, ANOINTED_PROCESSION])
        .hand(P0, &[SERVO_EXHIBITION])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = cast(&s, P0, &SERVO_EXHIBITION, vec![], Payment::from_pool());
    let s = act(&s, GameAction::pass(P0));
    let made =
        |s: &GameState| ["Servo Token", "Thopter Token"].map(|name| drcc_named(s, P0, name).len());
    let pass = GameAction::pass(P1);
    let first = act(&s, pass.clone());
    let other = ReplacementOrder {
        choice: first.replacement_choices[0].index,
        order: vec![1, 0],
    };
    let second = act(&s, pass.replacement_order(vec![other]));
    let mut both = [made(&first), made(&second)];
    both.sort();
    assert_eq!(both, [[4, 1], [4, 2]]);
}

/// Aetheric Amplifier: any color of mana; and as a sorcery, twice each kind
/// of counter on a permanent, or twice each kind you have.
#[test]
fn aetheric_amplifier_doubles_a_permanents_counters_or_yours() {
    let plus = CounterKind::PlusOnePlusOne;
    let oil = CounterKind::Named("oil".into());
    let board = |active| {
        let mut s = Scenario::new()
            .active_player(active)
            .battlefield(P0, &[AETHERIC_AMPLIFIER])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .counters(P1, &GRIZZLY_BEARS, plus.clone(), 2)
            .counters(P1, &GRIZZLY_BEARS, oil.clone(), 1)
            .mana(P0, ManaType::Colorless, 4)
            .build();
        s.player_mut(P0).set_counter(CounterKind::energy(), 3);
        s.player_mut(P0).set_counter(CounterKind::experience(), 1);
        s.player_mut(P1).set_counter(CounterKind::energy(), 5);
        s
    };
    let s = board(P0);
    let amplifier = bf(&s, P0, &AETHERIC_AMPLIFIER);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let i = ability_index(&s, amplifier, "Choose one");
    let double = |s: &GameState, mode, targets| {
        let action = GameAction::activate(P0, amplifier, i)
            .mode(mode)
            .targets(targets)
            .payment(Payment::from_pool())
            .build();
        apply(s, action, &ApplyFlags::NONE)
    };
    let on_bears = resolve_top(&double(&s, 0, vec![Target::Object(bears)]).unwrap());
    assert_eq!(on_bears.object(bears).unwrap().counter(&plus), 4);
    assert_eq!(on_bears.object(bears).unwrap().counter(&oil), 2);
    assert_eq!(on_bears.player(P0).energy(), 3);
    let mine = resolve_top(&double(&s, 1, vec![]).unwrap());
    assert_eq!(mine.player(P0).energy(), 6);
    assert_eq!(mine.player(P0).counter(&CounterKind::experience()), 2);
    assert_eq!(mine.player(P1).energy(), 5);
    assert_eq!(mine.object(bears).unwrap().counter(&plus), 2);
    let theirs = act(&board(P1), GameAction::pass(P1));
    assert!(double(&theirs, 1, vec![]).is_err(), "only as a sorcery");
    let blue = activate_for_mana(&s, P0, amplifier, 0, Payment::default(), ManaType::Blue);
    assert!(blue.is_ok());
}
