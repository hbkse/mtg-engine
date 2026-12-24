//! Case cards (rule 720) and the solved keyword (702.169): "To solve"
//! solves the Case at its controller's end step; "Solved —" abilities work
//! only while it's solved.

use crate::cards::ids::BEAR_CUB;
use crate::common::*;
use mtg_engine::*;

fn creature_count() -> Amount {
    Amount::Aggregate {
        over: Objects::Matching(ObjectFilter::creature().you_control()),
        what: Aggregate::Count,
    }
}

/// "To solve — You control two or more creatures." plus one ability of
/// each kind under "Solved —": creatures you control get +1/+0; whenever a
/// creature you control enters, you gain 1 life; "{0}: Draw a card."
fn test_case() -> CardDefinition {
    CardDefinition::case(OracleId::new("test-case"), "Test Case", "{0}")
        .to_solve(
            "You control two or more creatures.",
            Condition::AmountAtLeast {
                amount: creature_count(),
                n: 2,
            },
        )
        .solved(Ability::anthem(
            ObjectFilter::creature().you_control(),
            1,
            0,
        ))
        .solved(
            Ability::triggered(
                Trigger::enters(ObjectFilter::creature().you_control()),
                vec![],
                Effect::gain_life(1),
            )
            .with_text("Whenever a creature you control enters, you gain 1 life."),
        )
        .solved(Ability::activated(vec![], vec![], Effect::draw(1)).with_text("{0}: Draw a card."))
}

fn case_id() -> OracleId {
    OracleId::new("test-case")
}

fn is_solved(s: &GameState, id: ObjectId) -> bool {
    s.object(id).is_some_and(|o| o.solved)
}

fn at_end_step(s: &GameState) -> GameState {
    advance_until(s, |s| s.turn.step == Step::End && s.priority.is_some())
}

/// Rule 205.3h: a Case is an enchantment with the subtype Case.
#[test]
fn a_case_is_an_enchantment_case() {
    let def = test_case();
    assert_eq!(def.types, vec![CardType::Enchantment]);
    assert_eq!(def.subtypes, vec!["Case".to_string()]);
}

/// Rule 720.3a: at the beginning of your end step, if the condition holds,
/// the Case becomes solved (a `BecameSolved` event).
#[test]
fn a_case_solves_at_your_end_step_when_its_condition_holds() {
    let s = Scenario::new()
        .permanent(P0, test_case())
        .battlefield(P0, &[BEAR_CUB, BEAR_CUB])
        .build();
    let case = s
        .permanents()
        .find(|o| o.card.name == "Test Case")
        .unwrap()
        .id;
    assert!(!is_solved(&s, case));
    let s = at_end_step(&s);
    assert_eq!(s.stack.len(), 1, "the To solve ability triggered");
    let s = resolve_top(&s);
    assert!(is_solved(&s, case));
    assert!(s.history.this_turn.iter().any(
        |e| matches!(e, GameEvent::BecameSolved { object, player } if *object == case && *player == P0)
    ));
}

/// Rule 720.3a: with the condition false at your end step, nothing
/// triggers (an intervening "if", 603.4), and the Case stays unsolved.
#[test]
fn a_case_does_not_solve_when_its_condition_fails() {
    let s = Scenario::new()
        .permanent(P0, test_case())
        .battlefield(P0, &[BEAR_CUB])
        .build();
    let case = s
        .permanents()
        .find(|o| o.card.name == "Test Case")
        .unwrap()
        .id;
    let s = at_end_step(&s);
    assert!(s.stack.is_empty());
    assert!(!is_solved(&s, case));
}

/// Rule 720.3a: "your" end step: not an opponent's.
#[test]
fn a_case_does_not_solve_at_an_opponents_end_step() {
    let s = Scenario::new()
        .permanent(P0, test_case())
        .battlefield(P0, &[BEAR_CUB, BEAR_CUB])
        .active_player(P1)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let case = s
        .permanents()
        .find(|o| o.card.name == "Test Case")
        .unwrap()
        .id;
    let s = at_end_step(&s);
    assert_eq!(s.turn.active_player, P1);
    assert!(s.stack.is_empty());
    assert!(!is_solved(&s, case));
}

/// Rule 720.3a: "and this Case is not solved": a solved Case doesn't
/// trigger again.
#[test]
fn a_solved_case_does_not_trigger_again() {
    let s = Scenario::new()
        .permanent(P0, test_case())
        .solved(P0, &case_id())
        .battlefield(P0, &[BEAR_CUB, BEAR_CUB])
        .build();
    let s = at_end_step(&s);
    assert!(s.stack.is_empty());
}

/// Rule 603.4: the condition is checked again as the ability resolves:
/// with a creature gone in response, the Case isn't solved.
#[test]
fn a_cases_condition_is_checked_again_on_resolution() {
    let kill = CardDefinition::instant(OracleId::new("test-kill"), "Test Kill", "{0}").spell(
        vec![TargetSpec::object(ObjectFilter::creature())],
        Effect::Destroy(Objects::Target(0)),
    );
    let s = Scenario::new()
        .permanent(P0, test_case())
        .battlefield(P0, &[BEAR_CUB, BEAR_CUB])
        .card_in_hand(P0, kill)
        .build();
    let case = s
        .permanents()
        .find(|o| o.card.name == "Test Case")
        .unwrap()
        .id;
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = at_end_step(&s);
    assert_eq!(s.stack.len(), 1);
    let card = s.find_in_hand_named(P0, "Test Kill").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.stack.len(), 1, "the To solve ability is still waiting");
    let s = resolve_top(&s);
    assert!(!is_solved(&s, case));
}

/// Rules 702.169 / 702.169a-b: "Solved —" followed by ability text is an
/// ability (here a static one) that applies only as long as the Case is
/// solved.
#[test]
fn a_solved_static_ability_applies_only_while_solved() {
    let power = |solved: bool| {
        let mut sc = Scenario::new()
            .permanent(P0, test_case())
            .battlefield(P0, &[BEAR_CUB]);
        if solved {
            sc = sc.solved(P0, &case_id());
        }
        let s = sc.build();
        s.power(s.find_on_battlefield(P0, &BEAR_CUB).unwrap())
            .unwrap()
    };
    assert_eq!(power(false), 2);
    assert_eq!(power(true), 3);
}

/// Rule 702.169c: a "Solved —" triggered ability triggers only if the Case
/// is solved (it doesn't wait for it to be solved).
#[test]
fn a_solved_triggered_ability_triggers_only_while_solved() {
    let enter = |solved: bool| {
        let mut sc = Scenario::new()
            .permanent(P0, test_case())
            .card_in_hand(P0, crate::cards::card(&BEAR_CUB).unwrap())
            .mana(P0, ManaType::Green, 2);
        if solved {
            sc = sc.solved(P0, &case_id());
        }
        let s = sc.build();
        let bear = s.find_in_hand(P0, &BEAR_CUB).unwrap();
        let s = resolve_top(&cast_from(&s, P0, bear, vec![], Payment::from_pool()).unwrap());
        (s.stack.len(), resolve_all_life(&s))
    };
    let (stack, _) = enter(false);
    assert_eq!(stack, 0, "unsolved: nothing triggers");
    let (stack, life) = enter(true);
    assert_eq!(stack, 1, "solved: it triggers");
    assert_eq!(life, 21);
}

/// For clients: the board view lists a solved permanent's designation.
#[test]
fn the_board_view_shows_a_solved_case() {
    let s = Scenario::new()
        .permanent(P0, test_case())
        .solved(P0, &case_id())
        .build();
    let case = s.permanents().next().unwrap().id;
    let view = queries::board_view(&s);
    assert_eq!(view[&case.0].designations, vec!["solved".to_string()]);
}

fn resolve_all_life(s: &GameState) -> i32 {
    let mut s = s.clone();
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    s.player(P0).life
}

/// Rule 702.169d: a "Solved —" activated ability can be activated only if
/// the Case is solved.
#[test]
fn a_solved_activated_ability_needs_the_case_solved() {
    let s = Scenario::new()
        .permanent(P0, test_case())
        .unknown_library(P0, 2)
        .build();
    let case = s.permanents().next().unwrap().id;
    let i = ability_index(&s, case, "Draw a card");
    assert!(activate(&s, P0, case, i, vec![], Payment::default()).is_err());

    let s = Scenario::new()
        .permanent(P0, test_case())
        .solved(P0, &case_id())
        .unknown_library(P0, 2)
        .build();
    let case = s.permanents().next().unwrap().id;
    let s = resolve_top(&activate(&s, P0, case, i, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Rules 720.3b / 400.7: a solved Case that leaves the battlefield and
/// comes back is a new object, not solved.
#[test]
fn a_case_that_leaves_and_returns_is_unsolved() {
    let bounce = CardDefinition::instant(OracleId::new("test-bounce"), "Test Bounce", "{0}").spell(
        vec![TargetSpec::object(ObjectFilter::permanent())],
        Effect::ReturnToHand(Objects::Target(0)),
    );
    let s = Scenario::new()
        .permanent(P0, test_case())
        .solved(P0, &case_id())
        .card_in_hand(P0, bounce)
        .build();
    let case = s.permanents().next().unwrap().id;
    assert!(is_solved(&s, case));
    let card = s.find_in_hand_named(P0, "Test Bounce").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(case)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let card = s.find_in_hand_named(P0, "Test Case").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let back = s.permanents().find(|o| o.card.name == "Test Case").unwrap();
    assert_ne!(back.id, case);
    assert!(!back.solved);
}

/// Rule 720.3b: the solved designation isn't a copiable value: a copy of a
/// solved Case isn't solved.
#[test]
fn a_copy_of_a_solved_case_is_unsolved() {
    let copier = CardDefinition::instant(OracleId::new("test-copier"), "Test Copier", "{0}").spell(
        vec![TargetSpec::object(ObjectFilter::permanent())],
        Effect::CreateTokenCopies {
            attached_to: None,
            tapped: false,
            of: Objects::Target(0),
            count: 1.into(),
            extra: vec![],
            extra_subtypes: vec![],
            player: None,
            except: CopyExceptions::default(),
        },
    );
    let s = Scenario::new()
        .permanent(P0, test_case())
        .solved(P0, &case_id())
        .card_in_hand(P0, copier)
        .build();
    let case = s.permanents().next().unwrap().id;
    let card = s.find_in_hand_named(P0, "Test Copier").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(case)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let cases: Vec<_> = s
        .permanents()
        .filter(|o| o.card.name == "Test Case")
        .collect();
    assert_eq!(cases.len(), 2);
    assert!(cases.iter().any(|o| o.solved) && cases.iter().any(|o| !o.solved));
}

/// "Whenever you solve a Case" (rule 720.3a): it triggers as a Case its
/// controller controls becomes solved.
#[test]
fn whenever_you_solve_a_case_triggers() {
    let watcher = CardDefinition::enchantment(OracleId::new("test-watcher"), "Test Watcher", "{0}")
        .with_ability(
            Ability::triggered(Trigger::solves_case(Who::You), vec![], Effect::gain_life(3))
                .with_text("Whenever you solve a Case, you gain 3 life."),
        );
    let s = Scenario::new()
        .permanent(P0, test_case())
        .permanent(P0, watcher)
        .battlefield(P0, &[BEAR_CUB, BEAR_CUB])
        .build();
    let s = resolve_top(&at_end_step(&s));
    assert_eq!(s.stack.len(), 1, "the watcher triggered");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 23);
}
