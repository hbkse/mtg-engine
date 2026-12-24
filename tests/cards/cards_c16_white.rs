//! Behaviour tests for the white cards of Commander 2016 (C16): each test
//! puts the card in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

fn counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// P0's upkeep with Orzhov Advokist's trigger resolving, P0 asked first.
fn advokist() -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[ORZHOV_ADVOKIST, AJANI_CALLER_OF_THE_PRIDE])
        .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL]);
    resolve_top(&at_upkeep_of(s, P0))
}

fn attack_refused(s: &GameState, attacker: ObjectId, target: AttackTarget) -> bool {
    let s = advance_until(s, |s| {
        s.turn.active_player == P1 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let attack = AttackDeclaration { attacker, target };
    let attack = GameAction::declare_attackers(P1, vec![attack]).build();
    apply(&s, attack, &ApplyFlags::NONE).is_err()
}

/// The counters go on both players' choices at once, and nothing the taker
/// controls, not only the creature with counters, can attack you or your
/// planeswalkers in their next turn.
#[test]
fn orzhov_advokist_buys_a_turn_without_attacks() {
    let s = advokist();
    let own = bf(&s, P0, &ORZHOV_ADVOKIST);
    let (giant, angel) = (bf(&s, P1, &HILL_GIANT), bf(&s, P1, &SERRA_ANGEL));
    let s = choose(&s, P0, vec![own]);
    assert_eq!(counters(&s, own), 0, "not before everyone has chosen");
    let theirs = GameAction::ChooseObjects {
        player: P1,
        objects: vec![own],
    };
    assert!(apply(&s, theirs, &ApplyFlags::NONE).is_err());
    let s = choose(&s, P1, vec![giant]);
    assert_eq!((counters(&s, own), counters(&s, giant)), (2, 2));
    let ajani = AttackTarget::Planeswalker(bf(&s, P0, &AJANI_CALLER_OF_THE_PRIDE));
    for attacker in [giant, angel] {
        assert!(attack_refused(&s, attacker, AttackTarget::Player(P0)));
        assert!(attack_refused(&s, attacker, ajani));
    }
}

/// Your own creature growing holds nobody back, and the ban ends as your
/// next turn begins.
#[test]
fn orzhov_advokist_declined_or_over() {
    let s = advokist();
    let own = bf(&s, P0, &ORZHOV_ADVOKIST);
    let giant = bf(&s, P1, &HILL_GIANT);
    let took = |s: &GameState, mine: Vec<ObjectId>, theirs: Vec<ObjectId>| {
        choose(&choose(s, P0, mine), P1, theirs)
    };
    let declined = took(&s, vec![own], vec![]);
    assert!(!attack_refused(&declined, giant, AttackTarget::Player(P0)));
    let s = took(&s, vec![], vec![giant]);
    assert_eq!(counters(&s, own), 0);
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    let s = resolve_top(&to_upkeep_trigger(&s));
    let s = took(&s, vec![], vec![]);
    assert!(!attack_refused(&s, giant, AttackTarget::Player(P0)));
}

/// Whoever attacks, one attacking creature gains double strike, if you want.
#[test]
fn duelists_heritage_works_in_every_combat() {
    for attacker in [P0, P1] {
        let s = Scenario::new()
            .battlefield(P0, &[DUELISTS_HERITAGE])
            .battlefield(attacker, &[GRIZZLY_BEARS, HILL_GIANT])
            .active_player(attacker)
            .step(Step::DeclareAttackers)
            .build();
        let bears = bf(&s, attacker, &GRIZZLY_BEARS);
        let giant = bf(&s, attacker, &HILL_GIANT);
        let defender = if attacker == P0 { P1 } else { P0 };
        let s = attack(&s, attacker, &[bears], defender);
        let home = GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(giant)],
        };
        assert!(apply(&s, home, &ApplyFlags::NONE).is_err());
        let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
        let yes = option(&s, P0, 1);
        assert!(yes.has_keyword(bears, Keyword::DoubleStrike));
        let no = option(&s, P0, 0);
        assert!(!no.has_keyword(bears, Keyword::DoubleStrike));
    }
}

/// The player picks which attacker dies, and you get its toughness in
/// Soldiers, pumps included.
#[test]
fn entrapment_maneuver_makes_soldiers_of_an_attacker() {
    let s = plenty(Scenario::new(), P0)
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .hand(P0, &[ENTRAPMENT_MANEUVER, ENTRAPMENT_MANEUVER])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT, SERRA_ANGEL])
        .attached(P1, &HOLY_STRENGTH, P1, &GRIZZLY_BEARS)
        .build();
    let (bears, giant) = (bf(&s, P1, &GRIZZLY_BEARS), bf(&s, P1, &HILL_GIANT));
    let soldiers = |s: &GameState| s.creatures_controlled_by(P0).len();
    let s = attack(&s, P1, &[bears, giant], P0);
    let s = act(&s, GameAction::pass(P1));
    let s = plenty(Scenario::new(), P0).add_to(&s);
    let s = play(&s, P0, &ENTRAPMENT_MANEUVER, vec![Target::Player(P1)]);
    let angel = GameAction::ChooseObjects {
        player: P1,
        objects: vec![bf(&s, P1, &SERRA_ANGEL)],
    };
    assert!(
        apply(&s, angel, &ApplyFlags::NONE).is_err(),
        "not attacking"
    );
    let s = choose(&s, P1, vec![bears]);
    assert_eq!(soldiers(&s), 4, "2 and Holy Strength's 2");
    // No attacker of that player's: nothing.
    let s = act(&s, GameAction::pass(P1));
    let s = play(&s, P0, &ENTRAPMENT_MANEUVER, vec![Target::Player(P0)]);
    assert_eq!(soldiers(&s), 4);
}

/// Undaunted: {5}{W} against one opponent.
#[test]
fn sublime_exhalation_destroys_every_creature() {
    let with = |generic: u32| {
        let s = Scenario::new()
            .hand(P0, &[SUBLIME_EXHALATION])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT, SOL_RING])
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Colorless, generic)
            .build();
        try_cast(&s, P0, &SUBLIME_EXHALATION, vec![], Payment::from_pool())
    };
    assert!(with(4).is_err());
    let s = resolve_top(&with(5).unwrap());
    assert_eq!(s.permanents().count(), 1);
}
