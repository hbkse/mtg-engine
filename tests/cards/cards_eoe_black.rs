//! Behaviour tests for the black Edge of Eternities (EOE) cards: each test
//! casts, activates, triggers or attacks with the card and checks the
//! result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Blade of the Swarm: "When this creature enters, choose one — • Put two
/// +1/+1 counters on this creature. • Put target exiled card with warp on
/// the bottom of its owner's library."
#[test]
fn blade_of_the_swarm_puts_an_exiled_card_with_warp_on_the_bottom() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 4)
        .hand(P0, &[BLADE_OF_THE_SWARM])
        .exile(P1, &[POSSIBILITY_TECHNICIAN, BEAR_CUB])
        .library(P1, &[FOREST])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BLADE_OF_THE_SWARM,
        vec![],
        Payment::from_pool(),
    ));
    assert!(matches!(s.pending, Some(Decision::TriggerMode { .. })));
    let s = option(&s, P0, 1);
    let bear = exiled(&s, &BEAR_CUB);
    let technician = exiled(&s, &POSSIBILITY_TECHNICIAN);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bear)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "the Bear has no warp"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(technician)]));
    let library = &s.player(P1).library;
    assert_eq!(library.len(), 2);
    assert_eq!(
        s.object(library[1]).unwrap().card.oracle_id.as_ref(),
        Some(&POSSIBILITY_TECHNICIAN)
    );
}

fn warp(sources: &[ObjectId]) -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Warp),
        ..Payment::tap(sources)
    }
}

/// Timeline Culler: "You may cast this card from your graveyard using its
/// warp ability. Warp—{B}, Pay 2 life.": cast from the graveyard for {B}
/// and 2 life, it has haste, and it's exiled at the next end step, then
/// cast from exile on a later turn.
#[test]
fn timeline_culler_warps_from_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[SWAMP, SWAMP])
        .graveyard(P0, &[TIMELINE_CULLER])
        .library(P0, &[SWAMP; 5])
        .library(P1, &[SWAMP; 5])
        .build();
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let culler = s.find_in_graveyard(P0, &TIMELINE_CULLER).unwrap();
    assert!(
        cast_from(&s, P0, culler, vec![], Payment::tap(&swamps)).is_err(),
        "from the graveyard only with its warp cost"
    );
    let s = cast_from(&s, P0, culler, vec![], warp(&swamps[..1])).unwrap();
    assert_eq!(s.player(P0).life, 18, "paid 2 life");
    let s = resolve_top(&s);
    let culler = s.find_on_battlefield(P0, &TIMELINE_CULLER).unwrap();
    assert!(s.has_keyword(culler, Keyword::Haste));
    let mut g = Game { s };
    g.advance_to(1, Step::End);
    g.resolve_top();
    assert!(g.s.find_on_battlefield(P0, &TIMELINE_CULLER).is_none());
    let exiled = exiled(&g.s, &TIMELINE_CULLER);
    assert!(g.s.object(exiled).unwrap().warped_turn.is_some());
    g.advance_to(3, Step::PrecombatMain);
    let swamps = g.s.find_all_on_battlefield(P0, &SWAMP);
    let s = cast_from(&g.s, P0, exiled, vec![], Payment::tap(&swamps)).unwrap();
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &TIMELINE_CULLER).is_some());
}

/// Alpharael, Stonechosen: "Ward—Discard a card at random." (rule 701.9b)
#[test]
fn alpharael_wards_with_a_random_discard() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[ALPHARAEL_STONECHOSEN])
        .hand(P1, &[GIANT_GROWTH, FOREST, SWAMP])
        .mana(P1, ManaType::Green, 1)
        .build();
    let alpharael = s.find_on_battlefield(P0, &ALPHARAEL_STONECHOSEN).unwrap();
    let s = resolve_top(&cast(
        &s,
        P1,
        &GIANT_GROWTH,
        vec![Target::Object(alpharael)],
        Payment::from_pool(),
    ));
    let paid = option(&s, P1, 0);
    assert_eq!(paid.player(P1).hand.len(), 1);
    assert_eq!(paid.player(P1).graveyard.len(), 1);
    assert_eq!(paid.stack.len(), 1, "paid: Giant Growth stays");
    assert!(option(&s, P1, 1).stack.is_empty(), "declined: countered");
}

/// Alpharael, Stonechosen: "Void — Whenever Alpharael attacks, if a nonland
/// permanent left the battlefield this turn ..., defending player loses
/// half their life, rounded up."
#[test]
fn alpharael_halves_the_defenders_life_with_void() {
    let s = Scenario::new()
        .battlefield(P0, &[ALPHARAEL_STONECHOSEN, MOUNTAIN])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT])
        .life(P1, 15)
        .build();
    let alpharael = s.find_on_battlefield(P0, &ALPHARAEL_STONECHOSEN).unwrap();
    let to_attack = |s: &GameState| {
        let s = advance_until(s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        });
        attack(&s, P0, &[alpharael], P1)
    };
    // No void: no trigger.
    assert!(to_attack(&s).stack.is_empty());
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::tap(&s.find_all_on_battlefield(P0, &MOUNTAIN)),
    ));
    let s = resolve_top(&to_attack(&s));
    assert_eq!(s.player(P1).life, 7, "15 minus 8");
}

// ----- Collector numbers 108–128 --------------------------------------------

/// The +1/+1 counters on a permanent.
fn b2_plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Advances to the active player's end step (stopping with any end-step
/// triggers on the stack).
fn b2_to_end_step(s: &GameState) -> GameState {
    advance_until(s, |s| s.turn.step == Step::End)
}

/// Answers a pending choice of targets for a trigger, if there is one.
fn b2_trigger_targets(s: &GameState, targets: Vec<Target>) -> GameState {
    match &s.pending {
        Some(Decision::TriggerTargets { player, .. }) => choose_targets(s, *player, targets),
        _ => s.clone(),
    }
}

/// Insatiable Skittermaw: "Void — At the beginning of your end step, if a
/// nonland permanent left the battlefield this turn or a spell was warped
/// this turn, put a +1/+1 counter on this creature."
#[test]
fn insatiable_skittermaw_grows_with_void() {
    let s = Scenario::new()
        .battlefield(P0, &[INSATIABLE_SKITTERMAW])
        .build();
    let maw = s.find_on_battlefield(P0, &INSATIABLE_SKITTERMAW).unwrap();
    assert!(s.has_keyword(maw, Keyword::Menace));
    let quiet = b2_to_end_step(&s);
    assert!(quiet.stack.is_empty(), "no void: no trigger");

    let s = Scenario::new()
        .battlefield(P0, &[INSATIABLE_SKITTERMAW])
        .creature_died_this_turn(true)
        .build();
    let s = b2_to_end_step(&s);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(b2_plus(&s, maw), 1);
    assert_eq!(s.power(maw), Some(3));
}

/// Lightless Evangel: "Whenever you sacrifice another creature or artifact,
/// put a +1/+1 counter on this creature." Umbral Collar Zealot:
/// "Sacrifice another creature or artifact: Surveil 1."
#[test]
fn lightless_evangel_grows_when_umbral_collar_zealot_sacrifices() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[LIGHTLESS_EVANGEL, UMBRAL_COLLAR_ZEALOT, MONOIST_SENTRY],
        )
        .library(P0, &[FOREST, SWAMP])
        .build();
    let evangel = s.find_on_battlefield(P0, &LIGHTLESS_EVANGEL).unwrap();
    let zealot = s.find_on_battlefield(P0, &UMBRAL_COLLAR_ZEALOT).unwrap();
    let sentry = s.find_on_battlefield(P0, &MONOIST_SENTRY).unwrap();
    let index = ability_index(&s, zealot, "Surveil 1");
    let sac = |id| Payment {
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..Payment::from_pool()
    };
    assert!(
        activate(&s, P0, zealot, index, vec![], sac(zealot)).is_err(),
        "only another creature or artifact"
    );
    let s = activate(&s, P0, zealot, index, vec![], sac(sentry)).unwrap();
    assert!(s.find_in_graveyard(P0, &MONOIST_SENTRY).is_some());
    assert_eq!(s.stack.len(), 2, "the surveil and Evangel's trigger");
    let s = resolve_top(&s);
    assert_eq!(b2_plus(&s, evangel), 1);
    // Surveil 1: the Forest goes to the graveyard.
    let s = resolve_top(&s);
    let forest = s.player(P0).library[0];
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert_eq!(s.player(P0).library.len(), 1);
}

/// Lightless Evangel doesn't count sacrificing itself.
#[test]
fn lightless_evangel_ignores_its_own_sacrifice() {
    let s = Scenario::new()
        .battlefield(P0, &[LIGHTLESS_EVANGEL, UMBRAL_COLLAR_ZEALOT])
        .library(P0, &[FOREST])
        .build();
    let evangel = s.find_on_battlefield(P0, &LIGHTLESS_EVANGEL).unwrap();
    let zealot = s.find_on_battlefield(P0, &UMBRAL_COLLAR_ZEALOT).unwrap();
    let index = ability_index(&s, zealot, "Surveil 1");
    let s = activate(
        &s,
        P0,
        zealot,
        index,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(evangel)],
            ..Payment::from_pool()
        },
    )
    .unwrap();
    assert_eq!(s.stack.len(), 1, "only the surveil");
}

/// Monoist Circuit-Feeder: "When this creature enters, until end of turn,
/// target creature you control gets +X/+0 and target creature an opponent
/// controls gets -0/-X, where X is the number of artifacts you control."
#[test]
fn monoist_circuit_feeder_counts_artifacts() {
    let s = Scenario::new()
        .battlefield(P0, &[MONOIST_SENTRY])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[MONOIST_CIRCUIT_FEEDER])
        .mana(P0, ManaType::Black, 6)
        .build();
    let sentry = s.find_on_battlefield(P0, &MONOIST_SENTRY).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MONOIST_CIRCUIT_FEEDER,
        vec![],
        Payment::from_pool(),
    ));
    let feeder = s.find_on_battlefield(P0, &MONOIST_CIRCUIT_FEEDER).unwrap();
    assert!(s.has_keyword(feeder, Keyword::Flying));
    let s = choose_targets(&s, P0, vec![Target::Object(sentry), Target::Object(angel)]);
    let s = resolve_top(&s);
    // Two artifacts: the Sentry and the Circuit-Feeder.
    assert_eq!(s.power(sentry), Some(6));
    assert_eq!(s.toughness(sentry), Some(1));
    assert_eq!(s.power(angel), Some(4));
    assert_eq!(s.toughness(angel), Some(2));
}

/// Monoist Sentry: "Defender".
#[test]
fn monoist_sentry_cant_attack() {
    let s = Scenario::new().battlefield(P0, &[MONOIST_SENTRY]).build();
    let sentry = s.find_on_battlefield(P0, &MONOIST_SENTRY).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_attackers(
                P0,
                vec![AttackDeclaration {
                    attacker: sentry,
                    target: AttackTarget::Player(P1),
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

/// Perigee Beckoner: "When this creature enters, until end of turn, another
/// target creature you control gets +2/+0 and gains 'When this creature
/// dies, return it to the battlefield tapped under its owner's control.'"
#[test]
fn perigee_beckoner_returns_the_creature_that_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[PERIGEE_BECKONER, LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 5)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PERIGEE_BECKONER,
        vec![],
        Payment::from_pool(),
    ));
    let beckoner = s.find_on_battlefield(P0, &PERIGEE_BECKONER).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(beckoner)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "another creature"
    );
    let s = resolve_top(&b2_trigger_targets(&s, vec![Target::Object(bear)]));
    assert_eq!(s.power(bear), Some(4));
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    // The dies trigger.
    let s = resolve_top(&s);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).expect("returned");
    assert!(s.object(bear).unwrap().tapped);
    assert_eq!(s.power(bear), Some(2), "a new object");
}

/// Perigee Beckoner: "Warp {1}{B}".
#[test]
fn perigee_beckoner_warps() {
    let s = Scenario::new()
        .hand(P0, &[PERIGEE_BECKONER])
        .mana(P0, ManaType::Black, 2)
        .build();
    let card = s.find_in_hand(P0, &PERIGEE_BECKONER).unwrap();
    let s = cast_from(
        &s,
        P0,
        card,
        vec![],
        Payment {
            alternative: Some(AlternativeCost::Warp),
            ..Payment::from_pool()
        },
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &PERIGEE_BECKONER).is_some());
}

/// Requiem Monolith: "{T}: Until end of turn, target creature gains
/// 'Whenever this creature is dealt damage, you draw that many cards and
/// lose that much life.' That creature's controller may have this artifact
/// deal 1 damage to it. Activate only as a sorcery."
#[test]
fn requiem_monolith_lets_the_controller_take_damage_to_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[REQUIEM_MONOLITH])
        .battlefield(P1, &[SERRA_ANGEL])
        .library(P1, &[FOREST, FOREST, FOREST])
        .build();
    let monolith = s.find_on_battlefield(P0, &REQUIEM_MONOLITH).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let index = ability_index(&s, monolith, "Until end of turn");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            monolith,
            index,
            vec![Target::Object(angel)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    // The Angel's controller decides.
    match &s.pending {
        Some(Decision::EffectChoice { player, .. }) => assert_eq!(*player, P1),
        other => panic!("expected P1's choice, got {other:?}"),
    }
    let declined = option(&s, P1, 0);
    assert!(declined.stack.is_empty());
    assert_eq!(declined.player(P1).hand.len(), 0);

    let s = option(&s, P1, 1);
    assert_eq!(s.object(angel).unwrap().damage, 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).hand.len(), 1, "P1 draws");
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 20);
}

/// Scrounge for Eternity: "As an additional cost to cast this spell,
/// sacrifice an artifact or creature. Return target creature or Spacecraft
/// card with mana value 5 or less from your graveyard to the battlefield.
/// Then create a Lander token."
#[test]
fn scrounge_for_eternity_returns_a_spacecraft_and_makes_a_lander() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .graveyard(P0, &[LUMEN_CLASS_FRIGATE, SERRA_ANGEL, LIGHTNING_BOLT])
        .hand(P0, &[SCROUNGE_FOR_ETERNITY])
        .mana(P0, ManaType::Black, 3)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let frigate = s.find_in_graveyard(P0, &LUMEN_CLASS_FRIGATE).unwrap();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let pay = Payment {
        additional: vec![AdditionalCost::Sacrifice(bear)],
        ..Payment::from_pool()
    };
    assert!(
        try_cast(
            &s,
            P0,
            &SCROUNGE_FOR_ETERNITY,
            vec![Target::Object(bolt)],
            pay.clone()
        )
        .is_err()
    );
    assert!(
        try_cast(
            &s,
            P0,
            &SCROUNGE_FOR_ETERNITY,
            vec![Target::Object(frigate)],
            Payment::from_pool()
        )
        .is_err(),
        "the sacrifice is required"
    );
    let with_angel = resolve_top(&cast(
        &s,
        P0,
        &SCROUNGE_FOR_ETERNITY,
        vec![Target::Object(angel)],
        pay.clone(),
    ));
    assert!(with_angel.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    let s = resolve_top(&cast(
        &s,
        P0,
        &SCROUNGE_FOR_ETERNITY,
        vec![Target::Object(frigate)],
        pay,
    ));
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P0, &LUMEN_CLASS_FRIGATE).is_some());
    assert!(
        s.find_on_battlefield(P0, &cards::token_ids::LANDER)
            .is_some()
    );
}

/// Sothera, the Supervoid: "Whenever a creature you control dies, each
/// opponent chooses a creature they control and exiles it. At the beginning
/// of your end step, if a player controls no creatures, sacrifice Sothera,
/// then put a creature card exiled with it onto the battlefield under your
/// control with two additional +1/+1 counters on it."
#[test]
fn sothera_exiles_then_steals_at_end_step() {
    let s = Scenario::new()
        .battlefield(P0, &[SOTHERA_THE_SUPERVOID, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL, SAVANNAH_LIONS])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    // Both players control creatures: no end-step trigger.
    assert!(b2_to_end_step(&s).stack.is_empty());

    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice { player: P1, .. })
    ));
    let s = choose(&s, P1, vec![angel]);
    exiled(&s, &SERRA_ANGEL);
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_some());

    // P0 controls no creatures now.
    let s = b2_to_end_step(&s);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &SOTHERA_THE_SUPERVOID).is_none());
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).expect("stolen");
    assert_eq!(b2_plus(&s, angel), 2);
}

/// Sunset Saboteur: "Menace. Ward—Discard a card. Whenever this creature
/// attacks, put a +1/+1 counter on target creature an opponent controls."
#[test]
fn sunset_saboteur_feeds_an_opposing_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[SUNSET_SABOTEUR])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let saboteur = s.find_on_battlefield(P0, &SUNSET_SABOTEUR).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(saboteur, Keyword::Menace));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[saboteur], P1);
    let s = resolve_top(&b2_trigger_targets(&s, vec![Target::Object(bear)]));
    assert_eq!(b2_plus(&s, bear), 1);
}

/// Sunset Saboteur's ward: the opponent discards a card or the spell is
/// countered.
#[test]
fn sunset_saboteur_wards_with_a_discard() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SUNSET_SABOTEUR])
        .hand(P1, &[LIGHTNING_BOLT, FOREST])
        .mana(P1, ManaType::Red, 1)
        .build();
    let saboteur = s.find_on_battlefield(P0, &SUNSET_SABOTEUR).unwrap();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(saboteur)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "ward triggers");
    let s = resolve_top(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice { player: P1, .. })
    ));
    let declined = choose(&s, P1, vec![]);
    assert!(declined.stack.is_empty(), "countered");
    assert!(declined.find_on_battlefield(P0, &SUNSET_SABOTEUR).is_some());
    let forest = s.find_in_hand(P1, &FOREST).unwrap();
    let paid = choose(&s, P1, vec![forest]);
    assert_eq!(paid.player(P1).hand.len(), 0, "the Forest was discarded");
    let paid = resolve_top(&paid);
    assert!(paid.find_on_battlefield(P0, &SUNSET_SABOTEUR).is_none());
}

/// Susurian Dirgecraft: "When this Spacecraft enters, each opponent
/// sacrifices a nontoken creature of their choice."
#[test]
fn susurian_dirgecraft_makes_opponents_sacrifice_a_nontoken_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .permanent(
            P1,
            cards::token(&cards::token_ids::ROBOT_2_2_COLORLESS).unwrap(),
        )
        .hand(P0, &[SUSURIAN_DIRGECRAFT])
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SUSURIAN_DIRGECRAFT,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield_named(P1, "Robot Token").is_some());
    let ship = s.find_on_battlefield(P0, &SUSURIAN_DIRGECRAFT).unwrap();
    assert!(!s.characteristics(ship).unwrap().is_creature());
}

/// Susurian Dirgecraft: "7+ | Flying": a 4/3 flying artifact creature.
#[test]
fn susurian_dirgecraft_flies_at_seven() {
    let charge = mtg_engine::mechanics::station::charge();
    let s = Scenario::new()
        .battlefield(P0, &[SUSURIAN_DIRGECRAFT])
        .counters(P0, &SUSURIAN_DIRGECRAFT, charge.clone(), 6)
        .build();
    let ship = s.find_on_battlefield(P0, &SUSURIAN_DIRGECRAFT).unwrap();
    assert!(!s.characteristics(ship).unwrap().is_creature());
    assert!(!s.has_keyword(ship, Keyword::Flying));
    let s = Scenario::new()
        .battlefield(P0, &[SUSURIAN_DIRGECRAFT])
        .counters(P0, &SUSURIAN_DIRGECRAFT, charge, 7)
        .build();
    let ship = s.find_on_battlefield(P0, &SUSURIAN_DIRGECRAFT).unwrap();
    assert!(s.characteristics(ship).unwrap().is_creature());
    assert!(s.has_keyword(ship, Keyword::Flying));
    assert_eq!(s.power(ship), Some(4));
    assert_eq!(s.toughness(ship), Some(3));
}

/// Susurian Voidborn: "Whenever this creature or another creature or
/// artifact you control dies, target opponent loses 1 life and you gain 1
/// life."
#[test]
fn susurian_voidborn_drains_when_your_things_die() {
    let s = Scenario::new()
        .battlefield(P0, &[SUSURIAN_VOIDBORN, MONOIST_SENTRY])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let drained = |s: &GameState, target: ObjectId| {
        let s = resolve_top(&cast(
            s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(target)],
            Payment::from_pool(),
        ));
        let s = b2_trigger_targets(&s, vec![Target::Player(P1)]);
        if s.stack.is_empty() {
            s
        } else {
            resolve_top(&s)
        }
    };
    let sentry = s.find_on_battlefield(P0, &MONOIST_SENTRY).unwrap();
    let after = drained(&s, sentry);
    assert_eq!(after.player(P1).life, 19);
    assert_eq!(after.player(P0).life, 21);
    let voidborn = s.find_on_battlefield(P0, &SUSURIAN_VOIDBORN).unwrap();
    let after = drained(&s, voidborn);
    assert_eq!(after.player(P1).life, 19, "its own death");
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let after = drained(&s, bear);
    assert_eq!(after.player(P1).life, 20, "not an opponent's creature");
}

/// Swarm Culler: "Whenever this creature becomes tapped, you may sacrifice
/// another creature or artifact. If you do, draw a card."
#[test]
fn swarm_culler_sacrifices_to_draw_when_tapped() {
    let s = Scenario::new()
        .battlefield(P0, &[SWARM_CULLER, MONOIST_SENTRY])
        .library(P0, &[SWAMP])
        .build();
    let culler = s.find_on_battlefield(P0, &SWARM_CULLER).unwrap();
    assert!(s.has_keyword(culler, Keyword::Flying));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = resolve_top(&attack(&s, P0, &[culler], P1));
    assert!(s.pending.is_some(), "may sacrifice");
    let sentry = s.find_on_battlefield(P0, &MONOIST_SENTRY).unwrap();
    let declined = choose(&s, P0, vec![]);
    assert!(declined.find_on_battlefield(P0, &MONOIST_SENTRY).is_some());
    assert_eq!(declined.player(P0).hand.len(), 0);
    let paid = choose(&s, P0, vec![sentry]);
    assert!(paid.find_in_graveyard(P0, &MONOIST_SENTRY).is_some());
    assert_eq!(paid.player(P0).hand.len(), 1);
}

/// Temporal Intervention: "Void — This spell costs {2} less to cast if ...
/// Target opponent reveals their hand. You choose a nonland card from it.
/// That player discards that card."
#[test]
fn temporal_intervention_discards_a_nonland_card() {
    let position = |void: bool| {
        Scenario::new()
            .hand(P0, &[TEMPORAL_INTERVENTION])
            .hand(P1, &[LIGHTNING_BOLT, GIANT_GROWTH, FOREST])
            .mana(P0, ManaType::Black, 1)
            .creature_died_this_turn(void)
            .build()
    };
    assert!(
        try_cast(
            &position(false),
            P0,
            &TEMPORAL_INTERVENTION,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err(),
        "{{2}}{{B}} without void"
    );
    let s = resolve_top(&cast(
        &position(true),
        P0,
        &TEMPORAL_INTERVENTION,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let forest = s.find_in_hand(P1, &FOREST).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![forest]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "not a land"
    );
    let growth = s.find_in_hand(P1, &GIANT_GROWTH).unwrap();
    let s = choose(&s, P0, vec![growth]);
    assert!(s.find_in_graveyard(P1, &GIANT_GROWTH).is_some());
    assert_eq!(s.player(P1).hand.len(), 2);
}

/// Tragic Trajectory: "Target creature gets -2/-2 until end of turn. Void —
/// That creature gets -10/-10 until end of turn instead if ..."
#[test]
fn tragic_trajectory_shrinks_more_with_void() {
    let position = |void: bool| {
        Scenario::new()
            .battlefield(P1, &[SERRA_ANGEL])
            .hand(P0, &[TRAGIC_TRAJECTORY])
            .mana(P0, ManaType::Black, 1)
            .creature_died_this_turn(void)
            .build()
    };
    let cast_it = |s: &GameState| {
        let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
        let s = resolve_top(&cast(
            s,
            P0,
            &TRAGIC_TRAJECTORY,
            vec![Target::Object(angel)],
            Payment::from_pool(),
        ));
        (s, angel)
    };
    let (s, angel) = cast_it(&position(false));
    assert_eq!(s.power(angel), Some(2));
    assert_eq!(s.toughness(angel), Some(2));
    let (s, _) = cast_it(&position(true));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

/// Virus Beetle: "When this creature enters, each opponent discards a card."
#[test]
fn virus_beetle_makes_each_opponent_discard() {
    let s = Scenario::new()
        .hand(P0, &[VIRUS_BEETLE])
        .hand(P1, &[FOREST, SWAMP])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &VIRUS_BEETLE, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let swamp = s.find_in_hand(P1, &SWAMP).unwrap();
    let s = choose(&s, P1, vec![swamp]);
    assert!(s.find_in_graveyard(P1, &SWAMP).is_some());
    assert_eq!(s.player(P1).hand.len(), 1);
}

/// Voidforged Titan: "Void — At the beginning of your end step, if ..., you
/// draw a card and lose 1 life."
#[test]
fn voidforged_titan_draws_with_void() {
    let position = |void: bool| {
        Scenario::new()
            .battlefield(P0, &[VOIDFORGED_TITAN])
            .library(P0, &[SWAMP])
            .creature_died_this_turn(void)
            .build()
    };
    assert!(b2_to_end_step(&position(false)).stack.is_empty());
    let s = resolve_top(&b2_to_end_step(&position(true)));
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).life, 19);
}

/// Vote Out: "Convoke. Destroy target creature."
#[test]
fn vote_out_convokes_and_destroys() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[VOTE_OUT])
        .mana(P0, ManaType::Black, 2)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let helpers = [
        s.find_on_battlefield(P0, &BEAR_CUB).unwrap(),
        s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap(),
    ];
    let s = resolve_top(&cast(
        &s,
        P0,
        &VOTE_OUT,
        vec![Target::Object(angel)],
        Payment {
            additional: vec![AdditionalCost::Convoke(helpers.to_vec())],
            ..Payment::from_pool()
        },
    ));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert!(helpers.iter().all(|h| s.object(*h).unwrap().tapped));
}

/// Xu-Ifit, Osteoharmonist: "{T}: Return target creature card from your
/// graveyard to the battlefield. It's a Skeleton in addition to its other
/// types and has no abilities. Activate only as a sorcery."
#[test]
fn xu_ifit_returns_an_abilityless_skeleton() {
    let s = Scenario::new()
        .battlefield(P0, &[XU_IFIT_OSTEOHARMONIST])
        .graveyard(P0, &[SERRA_ANGEL])
        .graveyard(P1, &[BEAR_CUB])
        .build();
    let xu = s.find_on_battlefield(P0, &XU_IFIT_OSTEOHARMONIST).unwrap();
    let index = ability_index(&s, xu, "Skeleton");
    let bear = s.find_in_graveyard(P1, &BEAR_CUB).unwrap();
    assert!(
        activate(
            &s,
            P0,
            xu,
            index,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err(),
        "from your graveyard"
    );
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            xu,
            index,
            vec![Target::Object(angel)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let c = s.characteristics(angel).unwrap();
    assert!(c.has_subtype("Skeleton"));
    assert!(c.has_subtype("Angel"));
    assert!(!s.has_keyword(angel, Keyword::Flying));
    assert!(!s.has_keyword(angel, Keyword::Vigilance));
}

/// Zero Point Ballad: "Destroy all creatures with toughness X or less. You
/// lose X life. If X is 6 or more, return a creature card put into a
/// graveyard this way to the battlefield under your control."
#[test]
fn zero_point_ballad_destroys_small_creatures() {
    let position = || {
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .battlefield(P1, &[SERRA_ANGEL, SAVANNAH_LIONS])
            .graveyard(P1, &[LLANOWAR_ELVES])
            .hand(P0, &[ZERO_POINT_BALLAD])
            .mana(P0, ManaType::Black, 7)
            .build()
    };
    let s = resolve_top(&cast_x(
        &position(),
        P0,
        &ZERO_POINT_BALLAD,
        vec![],
        2,
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
    assert_eq!(s.player(P0).life, 18);
    assert!(s.pending.is_none(), "X below 6: nothing returns");

    let s = resolve_top(&cast_x(
        &position(),
        P0,
        &ZERO_POINT_BALLAD,
        vec![],
        6,
        Payment::from_pool(),
    ));
    let elves = s.find_in_graveyard(P1, &LLANOWAR_ELVES).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![elves]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "not put there this way"
    );
    let angel = s.find_in_graveyard(P1, &SERRA_ANGEL).unwrap();
    let s = choose(&s, P0, vec![angel]);
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
    assert_eq!(s.player(P0).life, 14);
}

use mtg_engine::mechanics::station::charge;

/// Player 0 casts Lightning Bolt (from hand, paid from the pool) at
/// `target`: with a nonland permanent dying, void is on.
fn bolt(s: &GameState, target: ObjectId) -> GameState {
    resolve_top(&cast(
        s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(target)],
        Payment::from_pool(),
    ))
}

/// Player 0 attacks player 1 with `attackers` in the next declare attackers
/// step.
fn attack_with(s: &GameState, attackers: &[ObjectId]) -> GameState {
    let s = advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    attack(&s, P0, attackers, P1)
}

/// Passes until the beginning of the end step (its triggers on the stack).
fn to_end_step(s: &GameState) -> GameState {
    advance_until(s, |s| s.turn.step == Step::End)
}

/// Answers a pending trigger-target choice, if any.
fn trigger_targets(s: &GameState, targets: Vec<Target>) -> GameState {
    if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(s, P0, targets)
    } else {
        s.clone()
    }
}

/// Archenemy's Charm, first mode: "Exile target creature or planeswalker."
#[test]
fn archenemys_charm_exiles_a_creature() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 3)
        .hand(P0, &[ARCHENEMYS_CHARM])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &ARCHENEMYS_CHARM,
        vec![Target::Object(bear)],
        Payment::from_pool(),
        Some(0),
    ));
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    exiled(&s, &BEAR_CUB);
}

/// Archenemy's Charm, second mode: "Return one or two target creature
/// and/or planeswalker cards from your graveyard to your hand."
#[test]
fn archenemys_charm_returns_one_or_two_creature_cards() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 3)
        .hand(P0, &[ARCHENEMYS_CHARM])
        .graveyard(P0, &[BEAR_CUB, SAVANNAH_LIONS, FOREST])
        .build();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let lions = s.find_in_graveyard(P0, &SAVANNAH_LIONS).unwrap();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let charm = s.find_in_hand(P0, &ARCHENEMYS_CHARM).unwrap();
    let with = |targets: Vec<ObjectId>| {
        apply(
            &s,
            GameAction::cast(P0, charm)
                .targets(targets.into_iter().map(Target::Object).collect())
                .payment(Payment::from_pool())
                .mode(Some(1))
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(with(vec![forest]).is_err(), "not a creature card");
    let both = resolve_top(&with(vec![bear, lions]).unwrap());
    assert!(both.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(both.find_in_hand(P0, &SAVANNAH_LIONS).is_some());
    let one = resolve_top(&with(vec![lions]).unwrap());
    assert!(one.find_in_hand(P0, &SAVANNAH_LIONS).is_some());
    assert!(one.find_in_graveyard(P0, &BEAR_CUB).is_some());
}

/// Archenemy's Charm, third mode: "Put two +1/+1 counters on target
/// creature you control. It gains lifelink until end of turn."
#[test]
fn archenemys_charm_grows_a_creature_with_lifelink() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 3)
        .hand(P0, &[ARCHENEMYS_CHARM])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let charm = s.find_in_hand(P0, &ARCHENEMYS_CHARM).unwrap();
    assert!(
        apply(
            &s,
            GameAction::cast(P0, charm)
                .targets(vec![Target::Object(lions)])
                .payment(Payment::from_pool())
                .mode(Some(2))
                .build(),
            &ApplyFlags::NONE,
        )
        .is_err(),
        "a creature you control"
    );
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &ARCHENEMYS_CHARM,
        vec![Target::Object(bear)],
        Payment::from_pool(),
        Some(2),
    ));
    assert_eq!(
        s.object(bear)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        2
    );
    assert_eq!(s.power(bear), Some(4));
    assert!(s.has_keyword(bear, Keyword::Lifelink));
}

/// Beamsaw Prospector: "When this creature dies, create a Lander token."
#[test]
fn beamsaw_prospector_leaves_a_lander() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P0, &[BEAMSAW_PROSPECTOR])
        .build();
    let prospector = s.find_on_battlefield(P0, &BEAMSAW_PROSPECTOR).unwrap();
    let s = resolve_top(&bolt(&s, prospector));
    assert!(s.find_in_graveyard(P0, &BEAMSAW_PROSPECTOR).is_some());
    assert!(
        s.find_on_battlefield(P0, &cards::token_ids::LANDER)
            .is_some()
    );
}

/// Chorale of the Void: "Whenever enchanted creature attacks, put target
/// creature card from defending player's graveyard onto the battlefield
/// under your control tapped and attacking."
#[test]
fn chorale_of_the_void_reanimates_from_the_defenders_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &CHORALE_OF_THE_VOID, P0, &BEAR_CUB)
        .graveyard(P0, &[SERRA_ANGEL])
        .graveyard(P1, &[SAVANNAH_LIONS])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_in_graveyard(P1, &SAVANNAH_LIONS).unwrap();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let s = attack_with(&s, &[bear]);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(angel)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "only the defending player's graveyard"
    );
    let s = resolve_top(&trigger_targets(&s, vec![Target::Object(lions)]));
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let lions = s.object(lions).unwrap();
    assert!(lions.tapped);
    assert!(lions.is_attacking());
    assert_eq!(lions.owner, P1);
}

/// Chorale of the Void: "Void — At the beginning of your end step, sacrifice
/// this Aura unless a nonland permanent left the battlefield this turn or a
/// spell was warped this turn."
#[test]
fn chorale_of_the_void_is_sacrificed_without_void() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &CHORALE_OF_THE_VOID, P0, &BEAR_CUB)
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    let without = resolve_top(&to_end_step(&s));
    assert!(
        without
            .find_in_graveyard(P0, &CHORALE_OF_THE_VOID)
            .is_some()
    );
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let with = resolve_top(&to_end_step(&bolt(&s, lions)));
    assert!(with.find_on_battlefield(P0, &CHORALE_OF_THE_VOID).is_some());
}

/// Comet Crawler: "Whenever this creature attacks, you may sacrifice
/// another creature or artifact. If you do, this creature gets +2/+0 until
/// end of turn."
#[test]
fn comet_crawler_sacrifices_for_power() {
    let s = Scenario::new()
        .battlefield(P0, &[COMET_CRAWLER, HULLCARVER, FOREST])
        .build();
    let crawler = s.find_on_battlefield(P0, &COMET_CRAWLER).unwrap();
    let hullcarver = s.find_on_battlefield(P0, &HULLCARVER).unwrap();
    let s = resolve_top(&attack_with(&s, &[crawler]));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::Sacrifice { candidates, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected a sacrifice, got {:?}", s.pending);
    };
    assert_eq!(candidates, vec![hullcarver], "another artifact or creature");
    assert_eq!(choose(&s, P0, vec![]).power(crawler), Some(2));
    let s = choose(&s, P0, vec![hullcarver]);
    assert!(s.find_in_graveyard(P0, &HULLCARVER).is_some());
    assert_eq!(s.power(crawler), Some(4));
    assert!(s.has_keyword(crawler, Keyword::Lifelink));
}

/// Dark Endurance: "This spell costs {1} less to cast if it targets a
/// blocking creature. Target creature gets +2/+0 and gains indestructible
/// until end of turn."
#[test]
fn dark_endurance_is_cheaper_on_a_blocker() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[SAVANNAH_LIONS])
        .battlefield(P0, &[BEAR_CUB, SWAMP])
        .hand(P0, &[DARK_ENDURANCE])
        .build();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let swamp = s.find_all_on_battlefield(P0, &SWAMP);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P1, &[lions], P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P0, bear, lions);
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &DARK_ENDURANCE,
            vec![Target::Object(lions)],
            Payment::tap(&swamp)
        )
        .is_err(),
        "the attacker isn't blocking: {{1}}{{B}}"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &DARK_ENDURANCE,
        vec![Target::Object(bear)],
        Payment::tap(&swamp),
    ));
    assert_eq!(s.power(bear), Some(4));
    assert!(s.has_keyword(bear, Keyword::Indestructible));
}

/// Decode Transmissions: "You draw two cards and lose 2 life. Void — ...
/// instead you draw two cards and each opponent loses 2 life."
#[test]
fn decode_transmissions_drains_with_void() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Red, 1)
        .hand(P0, &[DECODE_TRANSMISSIONS, LIGHTNING_BOLT])
        .library(P0, &[SWAMP, SWAMP, SWAMP])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let decode = |s: &GameState| {
        resolve_top(&cast(
            s,
            P0,
            &DECODE_TRANSMISSIONS,
            vec![],
            Payment::from_pool(),
        ))
    };
    let without = decode(&s);
    assert_eq!(without.player(P0).hand.len(), 3);
    assert_eq!(without.player(P0).life, 18);
    assert_eq!(without.player(P1).life, 20);
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let with = decode(&bolt(&s, bear));
    assert_eq!(with.player(P0).hand.len(), 2);
    assert_eq!(with.player(P0).life, 20);
    assert_eq!(with.player(P1).life, 18);
}

/// Depressurize: "Target creature gets -3/-0 until end of turn. Then if that
/// creature's power is 0 or less, destroy it."
#[test]
fn depressurize_destroys_a_creature_left_powerless() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 2)
        .hand(P0, &[DEPRESSURIZE])
        .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL])
        .build();
    let at = |card: &OracleId| {
        let target = s.find_on_battlefield(P1, card).unwrap();
        resolve_top(&cast(
            &s,
            P0,
            &DEPRESSURIZE,
            vec![Target::Object(target)],
            Payment::from_pool(),
        ))
    };
    let bear = at(&BEAR_CUB);
    assert!(bear.find_in_graveyard(P1, &BEAR_CUB).is_some());
    let angel = at(&SERRA_ANGEL);
    let id = angel.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert_eq!(angel.power(id), Some(1), "4 - 3 is still positive");
}

/// Dubious Delicacy: "Flash. When this artifact enters, up to one target
/// creature gets -3/-3 until end of turn."
#[test]
fn dubious_delicacy_shrinks_a_creature_as_it_enters() {
    let s = Scenario::new()
        .active_player(P1)
        .mana(P0, ManaType::Black, 3)
        .hand(P0, &[DUBIOUS_DELICACY])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DUBIOUS_DELICACY,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&trigger_targets(&s, vec![Target::Object(bear)]));
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P0, &DUBIOUS_DELICACY).is_some());
}

/// Dubious Delicacy: "{2}, {T}, Sacrifice this artifact: You gain 3 life."
/// and "{2}, {T}, Sacrifice this artifact: Target opponent loses 3 life."
#[test]
fn dubious_delicacy_is_food_or_poison() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 2)
        .battlefield(P0, &[DUBIOUS_DELICACY])
        .build();
    let food = s.find_on_battlefield(P0, &DUBIOUS_DELICACY).unwrap();
    let gain = ability_index(&s, food, "You gain 3 life");
    let gained = resolve_top(&activate(&s, P0, food, gain, vec![], Payment::from_pool()).unwrap());
    assert_eq!(gained.player(P0).life, 23);
    assert!(gained.find_in_graveyard(P0, &DUBIOUS_DELICACY).is_some());
    let lose = ability_index(&s, food, "Target opponent loses 3 life");
    let lost = resolve_top(
        &activate(
            &s,
            P0,
            food,
            lose,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(lost.player(P1).life, 17);
}

/// Elegy Acolyte: "Whenever one or more creatures you control deal combat
/// damage to a player, you draw a card and lose 1 life."
#[test]
fn elegy_acolyte_draws_on_combat_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[ELEGY_ACOLYTE, BEAR_CUB])
        .library(P0, &[SWAMP])
        .build();
    let acolyte = s.find_on_battlefield(P0, &ELEGY_ACOLYTE).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack_with(&s, &[acolyte, bear]);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && !s.stack.is_empty()
    });
    assert_eq!(s.stack.len(), 1, "one trigger for both creatures");
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 14);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).life, 23, "4 from lifelink, 1 lost");
}

/// Elegy Acolyte: "Void — At the beginning of your end step, if a nonland
/// permanent left the battlefield this turn ..., create a 2/2 colorless
/// Robot artifact creature token."
#[test]
fn elegy_acolyte_makes_a_robot_with_void() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P0, &[ELEGY_ACOLYTE])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let robot = cards::token_ids::ROBOT_2_2_COLORLESS;
    let without = to_end_step(&s);
    assert!(without.stack.is_empty());
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let with = resolve_top(&to_end_step(&bolt(&s, bear)));
    assert!(with.find_on_battlefield(P0, &robot).is_some());
}

/// Embrace Oblivion: "As an additional cost to cast this spell, sacrifice
/// an artifact or creature. Destroy target creature or Spacecraft."
#[test]
fn embrace_oblivion_destroys_a_creature_or_spacecraft() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 1)
        .hand(P0, &[EMBRACE_OBLIVION])
        .battlefield(P0, &[HULLCARVER])
        .battlefield(P1, &[LUMEN_CLASS_FRIGATE, SERRA_ANGEL])
        .build();
    let hullcarver = s.find_on_battlefield(P0, &HULLCARVER).unwrap();
    let embrace = |card: &OracleId, sacrifice: Vec<AdditionalCost>| {
        let target = s.find_on_battlefield(P1, card).unwrap();
        try_cast(
            &s,
            P0,
            &EMBRACE_OBLIVION,
            vec![Target::Object(target)],
            Payment {
                additional: sacrifice,
                ..Payment::from_pool()
            },
        )
    };
    assert!(
        embrace(&SERRA_ANGEL, vec![]).is_err(),
        "the sacrifice is required"
    );
    let s1 = resolve_top(
        &embrace(
            &LUMEN_CLASS_FRIGATE,
            vec![AdditionalCost::Sacrifice(hullcarver)],
        )
        .unwrap(),
    );
    assert!(s1.find_in_graveyard(P0, &HULLCARVER).is_some());
    assert!(s1.find_in_graveyard(P1, &LUMEN_CLASS_FRIGATE).is_some());
    let s2 =
        resolve_top(&embrace(&SERRA_ANGEL, vec![AdditionalCost::Sacrifice(hullcarver)]).unwrap());
    assert!(s2.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

/// Entropic Battlecruiser, 1+: "Whenever an opponent discards a card, they
/// lose 3 life."
#[test]
fn entropic_battlecruiser_punishes_discards_once_stationed() {
    let position = |charge_counters: u32| {
        Scenario::new()
            .battlefield(P1, &[ENTROPIC_BATTLECRUISER])
            .counters(P1, &ENTROPIC_BATTLECRUISER, charge(), charge_counters)
            .permanent(P0, discarder())
            .hand(P0, &[FOREST])
            .build()
    };
    let discard = |s: &GameState| {
        let forest = s.find_in_hand(P0, &FOREST).unwrap();
        let s = discard_for_life(s, forest);
        advance_until(&s, |s| s.stack.is_empty())
    };
    assert_eq!(discard(&position(0)).player(P0).life, 21);
    assert_eq!(discard(&position(1)).player(P0).life, 18);
}

/// Entropic Battlecruiser, 8+: "Flying, deathtouch. Whenever this
/// Spacecraft attacks, each opponent discards a card. Each opponent who
/// can't loses 3 life."
#[test]
fn entropic_battlecruiser_attacks_for_a_discard() {
    let position = |hand: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, &[ENTROPIC_BATTLECRUISER])
            .counters(P0, &ENTROPIC_BATTLECRUISER, charge(), 8)
            .hand(P1, hand)
            .build()
    };
    let s = position(&[FOREST]);
    let ship = s.find_on_battlefield(P0, &ENTROPIC_BATTLECRUISER).unwrap();
    assert!(s.has_keyword(ship, Keyword::Flying));
    assert!(s.has_keyword(ship, Keyword::Deathtouch));
    let attacked = |s: &GameState| {
        let s = attack_with(s, &[ship]);
        advance_until(&s, |s| s.stack.is_empty())
    };
    let discarded = attacked(&s);
    assert!(discarded.find_in_graveyard(P1, &FOREST).is_some());
    assert_eq!(discarded.player(P1).life, 17, "the 1+ trigger");
    let empty = attacked(&position(&[]));
    assert_eq!(empty.player(P1).life, 17, "couldn't discard");
}

/// Faller's Faithful: "When this creature enters, destroy up to one other
/// target creature. If that creature wasn't dealt damage this turn, its
/// controller draws two cards."
#[test]
fn fallers_faithful_repays_an_undamaged_creature() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Red, 1)
        .hand(P0, &[FALLERS_FAITHFUL, LIGHTNING_BOLT])
        .battlefield(P1, &[SERRA_ANGEL])
        .library(P1, &[FOREST, FOREST])
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let faithful = |s: &GameState| {
        let s = resolve_top(&cast(
            s,
            P0,
            &FALLERS_FAITHFUL,
            vec![],
            Payment::from_pool(),
        ));
        resolve_top(&trigger_targets(&s, vec![Target::Object(angel)]))
    };
    let undamaged = faithful(&s);
    assert!(undamaged.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert_eq!(undamaged.player(P1).hand.len(), 2);
    let damaged = faithful(&bolt(&s, angel));
    assert!(damaged.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert_eq!(damaged.player(P1).hand.len(), 0);
}

/// Fell Gravship: "When this Spacecraft enters, mill three cards, then
/// return a creature or Spacecraft card from your graveyard to your hand."
#[test]
fn fell_gravship_mills_and_returns_a_creature() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 3)
        .hand(P0, &[FELL_GRAVSHIP])
        .library(P0, &[BEAR_CUB, FOREST, SWAMP, SWAMP])
        .graveyard(P0, &[LUMEN_CLASS_FRIGATE])
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &FELL_GRAVSHIP,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P0).library.len(), 1);
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![forest]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a land isn't a creature or Spacecraft"
    );
    let spacecraft = s.find_in_graveyard(P0, &LUMEN_CLASS_FRIGATE).unwrap();
    let s1 = choose(&s, P0, vec![spacecraft]);
    assert!(s1.find_in_hand(P0, &LUMEN_CLASS_FRIGATE).is_some());
    let s2 = choose(&s, P0, vec![bear]);
    assert!(s2.find_in_hand(P0, &BEAR_CUB).is_some());
}

/// Fell Gravship: "8+ | Flying, lifelink" (a 3/2 artifact creature at 8+).
#[test]
fn fell_gravship_flies_at_eight() {
    let ship = |n: u32| {
        let s = Scenario::new()
            .battlefield(P0, &[FELL_GRAVSHIP])
            .counters(P0, &FELL_GRAVSHIP, charge(), n)
            .build();
        let id = s.find_on_battlefield(P0, &FELL_GRAVSHIP).unwrap();
        (s, id)
    };
    let (s, id) = ship(7);
    assert!(!s.is_creature(id));
    let (s, id) = ship(8);
    assert!(s.is_creature(id));
    assert_eq!(s.power(id), Some(3));
    assert!(s.has_keyword(id, Keyword::Flying));
    assert!(s.has_keyword(id, Keyword::Lifelink));
}

/// Gravblade Heavy: "As long as you control an artifact, this creature gets
/// +1/+0 and has deathtouch." Hullcarver: an artifact creature with
/// deathtouch.
#[test]
fn gravblade_heavy_needs_an_artifact() {
    let without = Scenario::new()
        .battlefield(P0, &[GRAVBLADE_HEAVY])
        .battlefield(P1, &[HULLCARVER])
        .build();
    let heavy = without.find_on_battlefield(P0, &GRAVBLADE_HEAVY).unwrap();
    assert_eq!(without.power(heavy), Some(3));
    assert!(!without.has_keyword(heavy, Keyword::Deathtouch));
    let with = Scenario::new()
        .battlefield(P0, &[GRAVBLADE_HEAVY, HULLCARVER])
        .build();
    let heavy = with.find_on_battlefield(P0, &GRAVBLADE_HEAVY).unwrap();
    let hullcarver = with.find_on_battlefield(P0, &HULLCARVER).unwrap();
    assert_eq!(with.power(heavy), Some(4));
    assert!(with.has_keyword(heavy, Keyword::Deathtouch));
    assert!(with.has_keyword(hullcarver, Keyword::Deathtouch));
}

/// Gravkill: "Exile target creature or Spacecraft."
#[test]
fn gravkill_exiles_a_creature_or_spacecraft() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 4)
        .hand(P0, &[GRAVKILL])
        .battlefield(P1, &[LUMEN_CLASS_FRIGATE, BEAR_CUB, DUBIOUS_DELICACY])
        .build();
    let at = |card: &OracleId| {
        let target = s.find_on_battlefield(P1, card).unwrap();
        try_cast(
            &s,
            P0,
            &GRAVKILL,
            vec![Target::Object(target)],
            Payment::from_pool(),
        )
    };
    assert!(at(&DUBIOUS_DELICACY).is_err(), "another artifact");
    let s1 = resolve_top(&at(&LUMEN_CLASS_FRIGATE).unwrap());
    exiled(&s1, &LUMEN_CLASS_FRIGATE);
    let s2 = resolve_top(&at(&BEAR_CUB).unwrap());
    exiled(&s2, &BEAR_CUB);
}

/// Gravpack Monoist: "Flying. When this creature dies, create a tapped 2/2
/// colorless Robot artifact creature token."
#[test]
fn gravpack_monoist_leaves_a_tapped_robot() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P0, &[GRAVPACK_MONOIST])
        .build();
    let monoist = s.find_on_battlefield(P0, &GRAVPACK_MONOIST).unwrap();
    assert!(s.has_keyword(monoist, Keyword::Flying));
    let s = resolve_top(&bolt(&s, monoist));
    let robot = s
        .find_on_battlefield(P0, &cards::token_ids::ROBOT_2_2_COLORLESS)
        .unwrap();
    assert!(s.object(robot).unwrap().tapped);
}

/// Hylderblade: "Equipped creature gets +3/+1."
#[test]
fn hylderblade_pumps_the_equipped_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &HYLDERBLADE, P0, &BEAR_CUB)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(s.power(bear), Some(5));
    assert_eq!(s.toughness(bear), Some(3));
}

/// Hylderblade: "Void — At the beginning of your end step, if a nonland
/// permanent left the battlefield this turn ..., attach this Equipment to
/// target creature you control."
#[test]
fn hylderblade_attaches_itself_with_void() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P0, &[HYLDERBLADE, BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let blade = s.find_on_battlefield(P0, &HYLDERBLADE).unwrap();
    assert!(to_end_step(&s).stack.is_empty(), "no void, no trigger");
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = to_end_step(&bolt(&s, lions));
    let s = resolve_top(&trigger_targets(&s, vec![Target::Object(bear)]));
    assert_eq!(s.object(blade).unwrap().attached_to, Some(bear));
    assert_eq!(s.power(bear), Some(5));
}

/// Hymn of the Faller: "Surveil 1, then you draw a card and lose 1 life.
/// Void — ... draw another card."
#[test]
fn hymn_of_the_faller_draws_another_with_void() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Red, 1)
        .hand(P0, &[HYMN_OF_THE_FALLER, LIGHTNING_BOLT])
        .library(P0, &[SWAMP, SWAMP, SWAMP])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let hymn = |s: &GameState| {
        let s = resolve_top(&cast(
            s,
            P0,
            &HYMN_OF_THE_FALLER,
            vec![],
            Payment::from_pool(),
        ));
        keep_all(&s)
    };
    let without = hymn(&s);
    assert_eq!(without.player(P0).hand.len(), 2, "the Bolt and one card");
    assert_eq!(without.player(P0).life, 19);
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let with = hymn(&bolt(&s, bear));
    assert_eq!(with.player(P0).hand.len(), 2, "two cards");
    assert_eq!(with.player(P0).life, 19);
}
