//! Behaviour tests for the white Transformers (BOT) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Prowl, Stoic Strategist: the exiled card's owner may play it for its cost
/// while it stays exiled; as they do, you draw and Prowl converts.
#[test]
fn prowl_lends_out_what_it_exiled() {
    let prowl = PROWL_STOIC_STRATEGIST_PROWL_PURSUIT_VEHICLE;
    let s = Scenario::new()
        .battlefield(P0, &[prowl.clone(), GRIZZLY_BEARS])
        .battlefield_tapped(P1, &[SAVANNAH_LIONS])
        .battlefield(P1, &[HILL_GIANT, PLAINS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .step(Step::DeclareAttackers)
        .build();
    let (id, lions, giant, bears) = (
        bf(&s, P0, &prowl),
        bf(&s, P1, &SAVANNAH_LIONS),
        bf(&s, P1, &HILL_GIANT),
        bf(&s, P0, &GRIZZLY_BEARS),
    );
    let s = attack(&s, P0, &[id], P1);
    // Tapped creatures and Vehicles only, and not Prowl itself.
    for refused in [giant, bears, id] {
        let targets = vec![Target::Object(refused)];
        let action = GameAction::ChooseTargets {
            player: P0,
            targets,
        };
        assert!(apply(&s, action, &ApplyFlags::NONE).is_err());
    }
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(lions)]));
    let card = exiled(&s, &SAVANNAH_LIONS);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain && s.priority == Some(P1)
    });
    let land = bf(&s, P1, &PLAINS);
    assert!(cast_from(&s, P1, card, vec![], Payment::default()).is_err());
    let s = cast_from(&s, P1, card, vec![], Payment::tap(&[land])).unwrap();
    let hand = s.player(P0).hand.len();
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), hand + 1);
    assert_eq!(face_name(&s, id), "Prowl, Pursuit Vehicle");
    assert!(!s.is_creature(id), "living metal is for your own turn");
}

/// Prowl, Pursuit Vehicle: a counter for each other creature or Vehicle, and
/// it converts as the ability resolves the second time in a turn, not after.
#[test]
fn prowl_converts_as_the_second_partner_arrives() {
    let prowl = PROWL_STOIC_STRATEGIST_PROWL_PURSUIT_VEHICLE;
    let s = plenty(
        Scenario::new()
            .battlefield_transformed(P0, std::slice::from_ref(&prowl))
            .hand(P0, &[MEMNITE, SMUGGLERS_COPTER, SOL_RING]),
        P0,
    )
    .build();
    let id = bf(&s, P0, &prowl);
    assert!(s.is_creature(id));
    let s = resolve_stack(&play(&s, P0, &MEMNITE, vec![]));
    let s = resolve_stack(&play(&s, P0, &SOL_RING, vec![]));
    assert_eq!((plus(&s, id), pt(&s, id)), (1, (3, 4)));
    assert_eq!(face_name(&s, id), "Prowl, Pursuit Vehicle");
    let s = resolve_stack(&play(&s, P0, &SMUGGLERS_COPTER, vec![]));
    assert_eq!((plus(&s, id), pt(&s, id)), (2, (5, 5)));
    assert_eq!(face_name(&s, id), "Prowl, Stoic Strategist");
}

/// Ratchet, Field Medic: converting it is a choice; when you do, an artifact
/// card worth no more than the life gained this turn comes back tapped.
#[test]
fn ratchet_repairs_what_the_life_gained_covers() {
    let ratchet = RATCHET_FIELD_MEDIC_RATCHET_RESCUE_RACER;
    let s = Scenario::new()
        .battlefield(P0, std::slice::from_ref(&ratchet))
        .graveyard(P0, &[BRONZE_SABLE, MYR_ENFORCER, GRIZZLY_BEARS])
        .hand(P0, &[HEALING_SALVE])
        .mana(P0, ManaType::White, 1)
        .build();
    let id = bf(&s, P0, &ratchet);
    let salve = s.find_in_hand(P0, &HEALING_SALVE).unwrap();
    let s = act(
        &s,
        GameAction::cast(P0, salve)
            .targets(vec![Target::Player(P0)])
            .mode(Some(0))
            .payment(Payment::from_pool())
            .build(),
    );
    let asked = resolve_top(&resolve_top(&s));
    let no = option(&asked, P0, 0);
    assert_eq!(face_name(&no, id), "Ratchet, Field Medic");
    assert!(no.stack.is_empty() && no.pending.is_none());
    let yes = option(&asked, P0, 1);
    assert_eq!(face_name(&yes, id), "Ratchet, Rescue Racer");
    let there = |c: &OracleId| Target::Object(yes.find_in_graveyard(P0, c).unwrap());
    // Three life: not the Enforcer (7), and not a card that isn't an artifact.
    for refused in [&MYR_ENFORCER, &GRIZZLY_BEARS] {
        let action = GameAction::ChooseTargets {
            player: P0,
            targets: vec![there(refused)],
        };
        assert!(apply(&yes, action, &ApplyFlags::NONE).is_err());
    }
    let s = resolve_top(&choose_targets(&yes, P0, vec![there(&BRONZE_SABLE)]));
    assert!(s.object(bf(&s, P0, &BRONZE_SABLE)).unwrap().tapped);
}

/// Ratchet, Rescue Racer: one or more nontoken artifacts of yours dying
/// convert it, only once each turn.
#[test]
fn ratchet_goes_back_to_work_as_artifacts_are_lost() {
    let ratchet = RATCHET_FIELD_MEDIC_RATCHET_RESCUE_RACER;
    let s = Scenario::new()
        .battlefield_transformed(P0, std::slice::from_ref(&ratchet))
        .battlefield(P0, &[MEMNITE])
        .battlefield(P1, &[ORNITHOPTER])
        .hand(P0, &[SHOCK, SHOCK])
        .mana(P0, ManaType::Red, 2)
        .build();
    let id = bf(&s, P0, &ratchet);
    let shock = |s: &GameState, at| resolve_stack(&play(s, P0, &SHOCK, vec![Target::Object(at)]));
    let theirs = shock(&s, bf(&s, P1, &ORNITHOPTER));
    assert_eq!(face_name(&theirs, id), "Ratchet, Rescue Racer");
    let mine = shock(&theirs, bf(&s, P0, &MEMNITE));
    assert_eq!(face_name(&mine, id), "Ratchet, Field Medic");
}
