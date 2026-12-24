//! Behaviour tests for the blue March of the Machine Commander (MOC)
//! cards, each checked against its oracle text.

use crate::common::*;

use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Deluxe Dragster: only Vehicles can block it; its damage lets you cast
/// an instant or sorcery card from that player's graveyard for free, which
/// is then exiled.
#[test]
fn deluxe_dragster_casts_from_the_damaged_players_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[DELUXE_DRAGSTER, GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .graveyard(P0, &[LIGHTNING_BOLT])
        .graveyard(P1, &[LIGHTNING_BOLT, SERRA_ANGEL])
        .build();
    let (car, bears) = (bf(&s, P0, &DELUXE_DRAGSTER), bf(&s, P0, &GRIZZLY_BEARS));
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let crew = s
        .abilities_of(car)
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .unwrap();
    let paid = Payment {
        additional: vec![AdditionalCost::Tap(vec![bears])],
        ..Payment::default()
    };
    let s = resolve_top(&activate(&s, P0, car, crew, vec![], paid).unwrap());
    let s = attack(&at_declare_attackers(&s), P0, &[car], P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(angel, car)]).is_err());
    let s = act(&s, GameAction::declare_blockers(P1, vec![]).build());
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let mine = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let theirs = s.find_in_graveyard(P1, &LIGHTNING_BOLT).unwrap();
    let action = GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(mine)],
    };
    assert!(apply(&s, action, &ApplyFlags::NONE).is_err());
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(theirs)]));
    let s = cast_from(&s, P0, theirs, vec![Target::Player(P1)], free()).unwrap();
    let s = resolve_stack(&s);
    assert_eq!(s.player(P1).life, 20 - 4 - 3);
    exiled(&s, &LIGHTNING_BOLT);
}

/// Schema Thief: a copy of target artifact that player controls.
#[test]
fn schema_thief_copies_the_damaged_players_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[SCHEMA_THIEF, LEONIN_SCIMITAR])
        .battlefield(P1, &[NEVINYRRALS_DISK, GRIZZLY_BEARS])
        .build();
    let s = hit_unblocked_to_targets(&s, bf(&s, P0, &SCHEMA_THIEF));
    let mine = bf(&s, P0, &LEONIN_SCIMITAR);
    let action = GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(mine)],
    };
    assert!(apply(&s, action, &ApplyFlags::NONE).is_err());
    let disk = bf(&s, P1, &NEVINYRRALS_DISK);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(disk)]));
    let copy = bf(&s, P0, &NEVINYRRALS_DISK);
    assert!(s.object(copy).unwrap().tapped, "it enters tapped");
    bf(&s, P1, &NEVINYRRALS_DISK);
}

fn hit_unblocked_to_targets(s: &GameState, attacker: ObjectId) -> GameState {
    let s = attack(&at_declare_attackers(s), P0, &[attacker], P1);
    advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    })
}

/// Teferi's Talent: a loyalty counter for each card you draw, and an
/// emblem that lets you activate loyalty abilities on any player's turn.
#[test]
fn teferis_talent_counts_draws_and_its_emblem_frees_loyalty_abilities() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[LILIANA_VESS])
        .attached(P0, &TEFERIS_TALENT, P0, &LILIANA_VESS)
        .counters(P0, &LILIANA_VESS, CounterKind::Loyalty, 9)
        .hand(P0, &[DIVINATION])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let liliana = bf(&s, P0, &LILIANA_VESS);
    let loyalty = |s: &GameState| s.object(liliana).unwrap().counter(&CounterKind::Loyalty);
    let s = resolve_stack(&play(&s, P0, &DIVINATION, vec![]));
    assert_eq!(loyalty(&s), 16);
    let i = ability_index(&s, liliana, "You get an emblem");
    let s = resolve_top(&activate(&s, P0, liliana, i, vec![], Payment::default()).unwrap());
    assert_eq!(loyalty(&s), 4);
    let plus_one = ability_index(&s, liliana, "Target player discards");
    let target = || vec![Target::Player(P1)];
    // Rule 606.3: still once a turn.
    assert!(activate(&s, P0, liliana, plus_one, target(), Payment::default()).is_err());
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep && s.priority == Some(P0)
    });
    let s = activate(&s, P0, liliana, plus_one, target(), Payment::default()).unwrap();
    assert_eq!(loyalty(&s), 5);
}

/// Herald of Hoofbeats: your other Knights have horsemanship too.
#[test]
fn herald_of_hoofbeats_leads_riders() {
    let s = Scenario::new()
        .battlefield(P0, &[HERALD_OF_HOOFBEATS, WHITE_KNIGHT, GRIZZLY_BEARS])
        .battlefield(P1, &[WHITE_KNIGHT])
        .build();
    let rides = |p, c: &OracleId| s.has_keyword(bf(&s, p, c), Keyword::Horsemanship);
    assert!(rides(P0, &HERALD_OF_HOOFBEATS) && rides(P0, &WHITE_KNIGHT));
    assert!(!rides(P0, &GRIZZLY_BEARS) && !rides(P1, &WHITE_KNIGHT));
}

/// Path of the Enigma: the target draws four; then both vote.
#[test]
fn path_of_the_enigma_draws_four_for_the_target() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[PATH_OF_THE_ENIGMA])
        .unknown_library(P1, 5)
        .build();
    let had = s.player(P1).hand.len();
    let s = play(&s, P0, &PATH_OF_THE_ENIGMA, vec![Target::Player(P1)]);
    assert_eq!(s.player(P1).hand.len(), had + 4);
    let s = option(&option(&s, P0, 1), P1, 0);
    assert!(s.pending.is_none() && s.stack.is_empty());
}
