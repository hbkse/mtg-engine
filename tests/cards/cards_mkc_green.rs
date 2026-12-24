//! Behaviour tests for the green Murders at Karlov Manor Commander (MKC)
//! cards: each test plays the card and checks the result against its oracle
//! text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// A `{0}` instant with this effect, named by its id.
fn free_instant(id: &str, effect: Effect) -> CardDefinition {
    CardDefinition::instant(OracleId::new(id), id, "{0}").spell(vec![], effect)
}

/// The disguise payment (casting face down, or turning face up).
fn disguise() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Disguise),
        ..Payment::from_pool()
    }
}

/// Casts `card` face down (disguise, {3}) and resolves it.
fn cast_disguised(s: &GameState, card: &OracleId) -> (GameState, ObjectId) {
    let id = s.find_in_hand(P0, card).unwrap();
    let s = resolve_top(&cast_from(s, P0, id, vec![], disguise()).unwrap());
    let face_down = *s.permanents_controlled_by(P0).last().unwrap();
    assert!(s.object(face_down).unwrap().face_down);
    (s, face_down)
}

/// Turns `id` face up for its disguise cost; its triggers are still to come.
fn turn_up(s: &GameState, id: ObjectId) -> GameState {
    act(
        s,
        GameAction::turn_face_up(P0, id).payment(disguise()).build(),
    )
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn clues(s: &GameState, player: PlayerId) -> usize {
    s.permanents()
        .filter(|o| o.card.name == "Clue Token" && o.controller == player)
        .count()
}

/// Experiment Twelve: "Whenever this creature or another creature you control
/// is turned face up, put +1/+1 counters on that creature equal to its
/// power." and "Disguise {4}{G}".
#[test]
fn experiment_twelve_doubles_what_is_turned_face_up() {
    let s = plenty(Scenario::new(), P0)
        .hand(
            P0,
            &[EXPERIMENT_TWELVE, CROWD_CONTROL_WARDEN, TRUE_IDENTITY],
        )
        .unknown_library(P0, 5)
        .build();
    let (s, twelve) = cast_disguised(&s, &EXPERIMENT_TWELVE);
    let s = resolve_top(&turn_up(&s, twelve));
    assert_eq!(pt(&s, twelve), (8, 8));
    assert!(s.has_keyword(twelve, Keyword::Trample));
    // Another creature: a 4/4 with a counter from its own ability.
    let (s, warden) = cast_disguised(&s, &CROWD_CONTROL_WARDEN);
    let s = resolve_top(&turn_up(&s, warden));
    assert_eq!(plus_counters(&s, warden), 6);
    assert_eq!(pt(&s, twelve), (8, 8), "only that creature");
}

/// Experiment Twelve: a permanent that isn't a creature once face up doesn't
/// trigger it.
#[test]
fn experiment_twelve_ignores_noncreatures_turned_face_up() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[EXPERIMENT_TWELVE])
        .hand(P0, &[TRUE_IDENTITY])
        .unknown_library(P0, 5)
        .build();
    let (s, identity) = cast_disguised(&s, &TRUE_IDENTITY);
    let s = turn_up(&s, identity);
    assert_eq!(s.stack.len(), 1, "True Identity's own trigger");
}

/// Innocuous Researcher: "Parley — Whenever this creature attacks, each
/// player reveals the top card of their library. For each nonland card
/// revealed this way, you investigate. Then each player draws a card."
#[test]
fn innocuous_researcher_investigates_for_each_nonland_card() {
    for (mine, theirs, found) in [
        (SHOCK, SHOCK, 2),
        (SHOCK, FOREST, 1),
        (FOREST, GRIZZLY_BEARS, 1),
        (FOREST, FOREST, 0),
    ] {
        let s = Scenario::new()
            .battlefield(P0, &[INNOCUOUS_RESEARCHER])
            .library(P0, &[mine.clone(), SHOCK])
            .library(P1, &[theirs.clone(), SHOCK])
            .build();
        let researcher = bf(&s, P0, &INNOCUOUS_RESEARCHER);
        let s = attack(&to_declare_attackers(&s), P0, &[researcher], P1);
        let s = resolve_top(&s);
        assert_eq!(
            (clues(&s, P0), clues(&s, P1)),
            (found, 0),
            "{mine} {theirs}"
        );
        assert!(s.find_in_hand(P0, &mine).is_some());
        assert!(s.find_in_hand(P1, &theirs).is_some());
        assert_eq!((s.player(P0).hand.len(), s.player(P1).hand.len()), (1, 1));
    }
}

/// Innocuous Researcher: "At the beginning of your end step, you may untap
/// all lands you control. If you do, you can't cast spells until your next
/// turn.", even once it has left.
#[test]
fn innocuous_researcher_untaps_your_lands_for_your_spells() {
    let kill = || {
        free_instant(
            "test-wrath",
            Effect::Destroy(Objects::Matching(ObjectFilter::creature())),
        )
    };
    let s = Scenario::new()
        .battlefield(P0, &[INNOCUOUS_RESEARCHER])
        .battlefield_tapped(P0, &[FOREST, FOREST])
        .battlefield_tapped(P1, &[ISLAND])
        .card_in_hand(P0, free_instant("test-free", Effect::gain_life(1)))
        .card_in_hand(P1, kill())
        .card_in_hand(P1, free_instant("test-free", Effect::gain_life(1)))
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let free = OracleId::new("test-free");
    let can_cast =
        |s: &GameState, p: PlayerId| try_cast(s, p, &free, vec![], Payment::from_pool()).is_ok();
    let untapped = |s: &GameState| {
        s.find_all_on_battlefield(P0, &FOREST)
            .iter()
            .filter(|f| !s.object(**f).unwrap().tapped)
            .count()
    };
    let s = resolve_top(&advance_until(&s, |s| {
        s.turn.step == Step::End && !s.stack.is_empty()
    }));
    let declined = option(&s, P0, 0);
    assert_eq!(untapped(&declined), 0);
    assert!(can_cast(&declined, P0));

    let s = option(&s, P0, 1);
    assert_eq!(untapped(&s), 2);
    assert!(s.object(bf(&s, P1, &ISLAND)).unwrap().tapped, "not yours");
    assert!(!can_cast(&s, P0));
    let s = play(
        &act(&s, GameAction::pass(P0)),
        P1,
        &OracleId::new("test-wrath"),
        vec![],
    );
    assert!(s.find_on_battlefield(P0, &INNOCUOUS_RESEARCHER).is_none());
    assert!(!can_cast(&s, P0));
    let theirs = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain
    });
    assert!(can_cast(&theirs, P1), "only you");
    assert!(!can_cast(&act(&theirs, GameAction::pass(P1)), P0));
    let next = advance_until(&theirs, |s| {
        s.turn.active_player == P0 && s.priority == Some(P0)
    });
    assert!(can_cast(&next, P0), "your next turn");
}

/// On the Trail: "Whenever you draw your second card each turn, you may put a
/// land card from your hand onto the battlefield tapped."
#[test]
fn on_the_trail_puts_a_land_onto_the_battlefield_tapped() {
    let s = Scenario::new()
        .battlefield(P0, &[ON_THE_TRAIL])
        .hand(P0, &[FOREST, SHOCK])
        .card_in_hand(P0, free_instant("test-draw-one", Effect::draw(1)))
        .card_in_hand(P0, free_instant("test-draw-two", Effect::draw(2)))
        .unknown_library(P0, 5)
        .build();
    let s = play(&s, P0, &OracleId::new("test-draw-one"), vec![]);
    assert!(s.stack.is_empty(), "the first card");
    let s = play(&s, P0, &OracleId::new("test-draw-two"), vec![]);
    assert_eq!(s.stack.len(), 1, "the second, not the third");
    let s = resolve_top(&s);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![shock]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a land card"
    );
    let declined = choose(&s, P0, vec![]);
    assert!(declined.find_on_battlefield(P0, &FOREST).is_none());
    let s = choose(&s, P0, vec![forest]);
    assert!(s.object(bf(&s, P0, &FOREST)).unwrap().tapped);
}

/// Printlifter Ooze: "Whenever this creature or another creature you control
/// is turned face up, create a 0/0 green Ooze creature token with trample.
/// The token enters with X +1/+1 counters on it, where X is the number of
/// other creatures you control." and "Disguise {3}{G}".
#[test]
fn printlifter_ooze_makes_an_ooze_as_big_as_your_other_creatures() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[GRIZZLY_BEARS, FOREST])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[PRINTLIFTER_OOZE, EXPERIMENT_TWELVE])
        .build();
    let (s, ooze) = cast_disguised(&s, &PRINTLIFTER_OOZE);
    let s = resolve_top(&turn_up(&s, ooze));
    assert!(s.has_keyword(ooze, Keyword::Deathtouch));
    let token = *s.permanents_controlled_by(P0).last().unwrap();
    assert!(s.object(token).unwrap().card.is_token);
    assert_eq!(
        plus_counters(&s, token),
        2,
        "the Bears and Printlifter Ooze"
    );
    assert_eq!(pt(&s, token), (2, 2));
    assert!(s.has_keyword(token, Keyword::Trample));
    assert!(s.characteristics(token).unwrap().has_subtype("Ooze"));

    // Another creature you control.
    let (s, twelve) = cast_disguised(&s, &EXPERIMENT_TWELVE);
    let s = turn_up(&s, twelve);
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&resolve_top(&s));
    let token = *s.permanents_controlled_by(P0).last().unwrap();
    assert_eq!(plus_counters(&s, token), 4);
}
