//! Behaviour tests for the red cards of The Brothers' War Commander (BRC),
//! each checked against its Oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

#[test]
fn blast_furnace_hellkite_is_offered_an_artifact_at_instant_speed() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .hand(P0, &[BLAST_FURNACE_HELLKITE])
        .battlefield(P0, &[GILDED_LOTUS, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let offering = |id| Payment {
        additional: vec![AdditionalCost::Offering(id)],
        ..Payment::from_pool()
    };
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let lotus = bf(&s, P0, &GILDED_LOTUS);
    let hellkite = |paid| try_cast(&s, P0, &BLAST_FURNACE_HELLKITE, vec![], paid);
    assert!(hellkite(Payment::from_pool()).is_err());
    assert!(hellkite(offering(bears)).is_err(), "not an artifact");
    // {7}{R}{R} less {5}.
    let s = resolve_top(&hellkite(offering(lotus)).unwrap());
    assert!(s.find_in_graveyard(P0, &GILDED_LOTUS).is_some());
    assert!(s.find_on_battlefield(P0, &BLAST_FURNACE_HELLKITE).is_some());
}

#[test]
fn blast_furnace_hellkite_gives_attackers_of_your_opponents_double_strike() {
    for (active, other) in [(P0, P1), (P1, P0)] {
        let s = Scenario::new()
            .active_player(active)
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[BLAST_FURNACE_HELLKITE])
            .battlefield(active, &[GRIZZLY_BEARS])
            .build();
        let bears = bf(&s, active, &GRIZZLY_BEARS);
        assert!(!s.has_keyword(bears, Keyword::DoubleStrike));
        let s = attack(&s, active, &[bears], other);
        assert_eq!(
            s.has_keyword(bears, Keyword::DoubleStrike),
            active == P0,
            "only creatures attacking your opponent"
        );
    }
}

#[test]
fn sardian_avenger_counts_their_artifacts_and_punishes_losing_them() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .hand(P0, &[SHATTER, SHATTER])
        .battlefield(P0, &[SARDIAN_AVENGER, SOL_RING])
        .battlefield(P1, &[SOL_RING, MIND_STONE])
        .mana(P0, ManaType::Red, 4)
        .build();
    let avenger = bf(&s, P0, &SARDIAN_AVENGER);
    let s = resolve_top(&attack(&s, P0, &[avenger], P1));
    assert_eq!(pt(&s, avenger), (3, 1));
    let shatter = |s: &GameState, player| {
        let ring = vec![Target::Object(bf(s, player, &SOL_RING))];
        resolve_stack(&cast(s, P0, &SHATTER, ring, Payment::from_pool()))
    };
    let s = shatter(&s, P0);
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 20), "yours");
    let s = shatter(&s, P1);
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 19));
    assert_eq!(pt(&s, avenger), (3, 1), "X was set as it resolved");
}

/// The Brothers' War with `lore` counters as P0's previous turn ends, its
/// next chapter waiting for its targets or on the stack.
fn brothers_war(lore: u32) -> GameState {
    let s = at_upkeep_of(
        Scenario::new()
            .battlefield(P0, &[THE_BROTHERS_WAR, SOL_RING, HILL_GIANT])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .counters(P0, &THE_BROTHERS_WAR, CounterKind::lore(), lore - 1),
        P0,
    );
    advance_until(&s, |s| {
        s.turn.step == Step::PrecombatMain && (s.pending.is_some() || !s.stack.is_empty())
    })
}

#[test]
fn the_brothers_war_makes_two_tapped_powerstones() {
    let s = Scenario::new()
        .hand(P0, &[THE_BROTHERS_WAR])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_stack(&cast(
        &s,
        P0,
        &THE_BROTHERS_WAR,
        vec![],
        Payment::from_pool(),
    ));
    let stones = s
        .permanents()
        .filter(|o| o.card.name == "Powerstone Token" && o.tapped)
        .count();
    assert_eq!(stones, 2);
}

#[test]
fn the_brothers_war_makes_each_player_attack_the_other() {
    let s = brothers_war(1);
    let both = vec![Target::Player(P0), Target::Player(P1)];
    let s = resolve_top(&choose_targets(&s, P0, both));
    let (giant, bears) = (bf(&s, P0, &HILL_GIANT), bf(&s, P1, &GRIZZLY_BEARS));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(try_declare_attack(&s, P0, &[], P1).is_err());
    let s = attack(&s, P0, &[giant], P1);
    let theirs = |s: &GameState| {
        matches!(
            s.pending,
            Some(Decision::DeclareAttackers { player: P1, .. })
        )
    };
    let s = advance_until(&s, theirs);
    assert!(try_declare_attack(&s, P1, &[], P0).is_err());
    let s = attack(&s, P1, &[bears], P0);
    // Your next turn: it's over (chapter III needs answering first).
    let s = advance_until(&s, |s| s.turn.active_player == P0);
    let s = advance_until(&s, |s| s.pending.is_some());
    let me = vec![Target::Player(P1), Target::Object(bears)];
    let s = resolve_top(&choose_targets(&s, P0, me));
    let s = to_declare_attackers(&s);
    assert!(try_declare_attack(&s, P0, &[], P1).is_ok());
}

#[test]
fn the_brothers_war_deals_x_to_two_different_targets() {
    let s = brothers_war(2);
    let bears = Target::Object(bf(&s, P1, &GRIZZLY_BEARS));
    let twice = GameAction::ChooseTargets {
        player: P0,
        targets: vec![bears, bears],
    };
    assert!(apply(&s, twice, &ApplyFlags::NONE).is_err());
    let s = resolve_top(&choose_targets(&s, P0, vec![bears, Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 19, "one artifact");
    assert_eq!(s.object(bf(&s, P1, &GRIZZLY_BEARS)).unwrap().damage, 1);
    assert!(s.find_in_graveyard(P0, &THE_BROTHERS_WAR).is_some());
}

/// "That player" is who controlled the artifact, not who owns it.
#[test]
fn sardian_avenger_hits_whoever_controlled_a_borrowed_artifact() {
    let s = Scenario::new()
        .hand(P0, &[HARMLESS_OFFERING, SHATTER])
        .battlefield(P0, &[SARDIAN_AVENGER, SOL_RING])
        .mana(P0, ManaType::Red, 5)
        .build();
    let ring = bf(&s, P0, &SOL_RING);
    let s = give_away(&s, P0, ring);
    let target = vec![Target::Object(ring)];
    let s = resolve_stack(&cast(&s, P0, &SHATTER, target, Payment::from_pool()));
    assert!(s.find_in_graveyard(P0, &SOL_RING).is_some());
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 19));
}

/// Farid, Enterprising Salvager: a Scrap for a nontoken artifact; an artifact
/// sacrificed for one of three things.
#[test]
fn farid_salvages_scrap() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[FARID_ENTERPRISING_SALVAGER, SOL_RING])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[FOREST])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let farid = bf(&s, P0, &FARID_ENTERPRISING_SALVAGER);
    let scrap = |s: &GameState| s.find_on_battlefield_named(P0, "Scrap");
    let used = |s: &GameState, what, mode, targets| {
        let i = ability_index(s, farid, "Sacrifice an artifact");
        let action = GameAction::activate(P0, farid, i)
            .mode(mode)
            .targets(targets)
            .payment(Payment {
                additional: vec![AdditionalCost::Sacrifice(what)],
                ..Payment::from_pool()
            });
        act(s, action.build())
    };
    let s = resolve_stack(&used(&s, bf(&s, P0, &SOL_RING), 0, vec![]));
    assert_eq!(pt(&s, farid), (4, 4));
    assert!(s.has_keyword(farid, Keyword::Menace));
    let piece = scrap(&s).unwrap();
    let giant = vec![Target::Object(bf(&s, P1, &HILL_GIANT))];
    let goaded = resolve_top(&used(&s, piece, 1, giant));
    assert!(
        goaded.stack.is_empty() && scrap(&goaded).is_none(),
        "a token"
    );
    let combat = advance_until(&goaded, |s| {
        s.turn.active_player == P1 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(try_declare_attack(&combat, P1, &[], P0).is_err());
    let looted = resolve_top(&used(&s, piece, 2, vec![]));
    assert!(looted.find_in_graveyard(P0, &FOREST).is_some());
    assert_eq!(looted.player(P0).hand.len(), 1);
}
