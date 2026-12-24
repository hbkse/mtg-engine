//! Combat (rules 506-511): attacking and blocking, combat keywords, attack
//! and block restrictions and requirements, protection, removing attackers
//! and additional combat phases.

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

#[test]
fn combat_damage_lifelink_and_summoning_sickness() {
    let mut g = Game::from(
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[HEALERS_HAWK, BEAR_CUB, FOREST, FOREST])
            .hand(P0, &[BEAR_CUB])
            .library(P0, &[FOREST; 5])
            .library(P1, &[FOREST; 5]),
    );
    let hawk = g.bf(P0, &HEALERS_HAWK);
    let bear = g.bf(P0, &BEAR_CUB);
    let forests = g.s.find_all_on_battlefield(P0, &FOREST);
    assert_eq!(g.s.pending, Some(Decision::DeclareAttackers { player: P0 }));
    assert_eq!(g.s.expected_actor(), Some(P0));

    // Opponent can't answer someone else's decision.
    assert_eq!(
        g.rejected(GameAction::declare_attackers(P1, vec![]).build()),
        InvalidAction::WrongPlayer {
            player: P1,
            expected: P0
        }
    );
    g.attack(P0, &[hawk, bear], P1);
    assert!(g.s.object(bear).unwrap().tapped, "attacking taps");
    g.advance_to(1, Step::DeclareBlockers);
    assert_eq!(g.s.pending, Some(Decision::declare_blockers(P1)));
    g.block(P1, &[]);
    g.advance_to(1, Step::CombatDamage);
    assert_eq!(g.life(P1), 17);
    assert_eq!(g.life(P0), 21, "lifelink");
    g.advance_to(1, Step::PostcombatMain);
    assert!(
        !g.s.object(bear).unwrap().is_attacking(),
        "removed from combat"
    );

    // A creature cast this turn can't attack (rule 302.6).
    let cub = g.hand(P0, &BEAR_CUB);
    g.act(
        GameAction::cast(P0, cub)
            .payment(Payment::tap(&forests))
            .build(),
    );
    g.resolve_top();
    g.advance_to(3, Step::DeclareAttackers);
    let sick = g.s.creatures_controlled_by(P0);
    assert_eq!(sick.len(), 3);
    // Everything untapped and is no longer sick on P0's next turn.
    for id in &sick {
        assert!(!g.s.object(*id).unwrap().summoning_sick);
        assert!(!g.s.object(*id).unwrap().tapped);
    }
}

#[test]
fn blocking_flying_deathtouch_and_trample() {
    // Tajuru Pathwarden is a 5/4 with vigilance and trample; Thornweald
    // Archer a 2/1 with reach and deathtouch.
    let mut g = Game::from(
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[SERRA_ANGEL, TAJURU_PATHWARDEN])
            .battlefield(P1, &[BEAR_CUB, THORNWEALD_ARCHER]),
    );
    let angel = g.bf(P0, &SERRA_ANGEL);
    let pathwarden = g.bf(P0, &TAJURU_PATHWARDEN);
    let bear = g.bf(P1, &BEAR_CUB);
    let archer = g.bf(P1, &THORNWEALD_ARCHER);
    g.attack(P0, &[angel, pathwarden], P1);
    assert!(!g.s.object(angel).unwrap().tapped, "vigilance");
    g.advance_to(1, Step::DeclareBlockers);
    // Bear can't block a flyer.
    let err = g.rejected(
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: bear,
                attacker: angel,
            }],
        )
        .build(),
    );
    assert!(matches!(err, InvalidAction::IllegalBlocker { .. }), "{err}");
    // Archer (reach, deathtouch) blocks the angel; bear chumps the trampler.
    g.block(P1, &[(archer, angel), (bear, pathwarden)]);
    g.advance_to(1, Step::PostcombatMain);
    assert!(g.s.object(angel).is_none(), "angel died to deathtouch");
    assert!(g.s.find_in_graveyard(P0, &SERRA_ANGEL).is_some());
    assert!(
        g.s.find_in_graveyard(P1, &THORNWEALD_ARCHER).is_some(),
        "archer took 4 damage"
    );
    assert!(g.s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert_eq!(
        g.life(P1),
        17,
        "trample: 5 power, 2 lethal to the bear, 3 through"
    );
}

#[test]
fn first_strike_kills_before_regular_damage() {
    // Build an ad-hoc first striker: the engine only needs the keyword.
    let knight = CardDefinition::creature(
        OracleId::new("test-knight"),
        "Test Knight",
        "{1}{W}",
        &["Knight"],
        2,
        2,
    )
    .with_keywords(&[Keyword::FirstStrike]);
    let mut g = Game::from(
        Scenario::new()
            .step(Step::DeclareAttackers)
            .permanent(P0, knight)
            .battlefield(P1, &[BEAR_CUB]),
    );
    let knight = g.s.find_on_battlefield_named(P0, "Test Knight").unwrap();
    let bear = g.bf(P1, &BEAR_CUB);
    g.attack(P0, &[knight], P1);
    g.advance_to(1, Step::DeclareBlockers);
    g.block(P1, &[(bear, knight)]);
    g.advance_to(1, Step::FirstStrikeCombatDamage);
    assert!(
        g.s.object(bear).is_none(),
        "bear died in the first-strike step"
    );
    g.advance_to(1, Step::CombatDamage);
    assert_eq!(
        g.s.object(knight).unwrap().damage,
        0,
        "the bear never dealt damage"
    );
}

#[test]
fn attacks_each_combat_if_able_and_cant_be_blocked_by() {
    // Juggernaut must attack (508.1d); Stromkirk Noble can't be blocked by Humans.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[JUGGERNAUT, STROMKIRK_NOBLE])
        .battlefield(P1, &[CATHAR_COMMANDO])
        .build();
    let juggernaut = s.find_on_battlefield(P0, &JUGGERNAUT).unwrap();
    let noble = s.find_on_battlefield(P0, &STROMKIRK_NOBLE).unwrap();
    let commando = s.find_on_battlefield(P1, &CATHAR_COMMANDO).unwrap();
    let err = apply(
        &s,
        GameAction::declare_attackers(
            P0,
            vec![AttackDeclaration {
                attacker: noble,
                target: AttackTarget::Player(P1),
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    )
    .unwrap_err();
    assert!(
        matches!(err, InvalidAction::IllegalAttacker { .. }),
        "{err}"
    );
    let s = attack(&s, P0, &[juggernaut, noble], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let err = apply(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: commando,
                attacker: noble,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    )
    .unwrap_err();
    assert!(matches!(err, InvalidAction::IllegalBlocker { .. }), "{err}");
    let s = apply(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: commando,
                attacker: juggernaut,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(s.is_ok(), "the Human may block the Juggernaut");
}

#[test]
fn rogues_passage_makes_a_creature_unblockable() {
    let s = Scenario::new()
        .battlefield(P0, &[ROGUES_PASSAGE, BEAR_CUB])
        .battlefield(P0, &[FOREST; 4])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let passage = s.find_on_battlefield(P0, &ROGUES_PASSAGE).unwrap();
    let my_bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let their_bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = apply(
        &s,
        GameAction::activate(P0, passage, 1)
            .targets(vec![Target::Object(my_bear)])
            .payment(Payment::tap(&forests))
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert!(s.object(passage).unwrap().tapped);
    assert_eq!(s.stack.len(), 1, "not a mana ability: uses the stack");
    let s = resolve_top(&s);
    assert!(s.cant_be_blocked(my_bear));

    // Move to combat and try to block it.
    let mut s = s;
    while s.pending != Some(Decision::DeclareAttackers { player: P0 }) {
        s = apply(&s, GameAction::pass(s.priority.unwrap()), &ApplyFlags::NONE).unwrap();
    }
    let s = apply(
        &s,
        GameAction::declare_attackers(
            P0,
            vec![AttackDeclaration {
                attacker: my_bear,
                target: AttackTarget::Player(P1),
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let s = resolve_top(&s); // both pass: declare blockers
    assert_eq!(s.pending, Some(Decision::declare_blockers(P1)));
    let err = apply(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: their_bear,
                attacker: my_bear,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    )
    .unwrap_err();
    assert!(matches!(err, InvalidAction::IllegalBlocker { .. }), "{err}");
}

#[test]
fn protection_from_everything() {
    // Progenitus (rule 702.16b): can't be targeted, takes no damage.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[PROGENITUS])
        .battlefield(P1, &[BEAR_CUB, MOUNTAIN, MOUNTAIN])
        .hand(P1, &[SCORCHING_DRAGONFIRE])
        .build();
    let progenitus = s.find_on_battlefield(P0, &PROGENITUS).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[progenitus], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let err = apply(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: bear,
                attacker: progenitus,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    )
    .unwrap_err();
    assert!(matches!(err, InvalidAction::IllegalBlocker { .. }), "{err}");
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[PROGENITUS])
        .battlefield(P1, &[MOUNTAIN, MOUNTAIN])
        .hand(P1, &[SCORCHING_DRAGONFIRE])
        .build();
    let progenitus = s.find_on_battlefield(P0, &PROGENITUS).unwrap();
    let mountains = s.find_all_on_battlefield(P1, &MOUNTAIN);
    let err = try_cast(
        &s,
        P1,
        &SCORCHING_DRAGONFIRE,
        vec![Target::Object(progenitus)],
        Payment::tap(&mountains),
    )
    .unwrap_err();
    assert!(matches!(err, InvalidAction::IllegalTarget { .. }), "{err}");
}

#[test]
fn aetherize_bounces_attackers() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .battlefield(P1, &[ISLAND; 4])
        .hand(P1, &[AETHERIZE])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = apply(
        &s,
        GameAction::declare_attackers(
            P0,
            vec![AttackDeclaration {
                attacker: bear,
                target: AttackTarget::Player(P1),
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    assert_eq!(s.priority, Some(P1));
    let islands = s.find_all_on_battlefield(P1, &ISLAND);
    let s = resolve_top(&cast(&s, P1, &AETHERIZE, vec![], Payment::tap(&islands)));
    assert!(
        s.find_in_hand(P0, &BEAR_CUB).is_some(),
        "the attacker went back to hand"
    );
    assert_eq!(
        s.object(lions).map(|o| o.zone),
        Some(Zone::Battlefield),
        "the non-attacker stayed"
    );
}

#[test]
fn aurelia_gives_an_additional_combat_phase() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[AURELIA_THE_WARLEADER, BEAR_CUB])
        .build();
    let aurelia = s.find_on_battlefield(P0, &AURELIA_THE_WARLEADER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&attack(&s, P0, &[aurelia, bear], P1));
    assert!(!s.object(bear).unwrap().tapped, "untapped by the trigger");
    assert_eq!(s.turn.extra_combat_ids.len(), 1);
    // Rule 500.8: after this combat phase, another declare attackers step.
    let s = advance_until(&s, |s| {
        s.player(P1).life == 15 && s.turn.step == Step::EndOfCombat
    });
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert_eq!(s.turn.number, 1, "same turn");
    let s = resolve_top(&attack(&s, P0, &[aurelia, bear], P1));
    assert_eq!(
        s.stack.len(),
        0,
        "the once-per-turn trigger doesn't fire again"
    );
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P1).life, 10);
}

#[test]
fn steel_hellkite_x_ability_and_rats_that_cant_block() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[STEEL_HELLKITE, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS])
        .build();
    let hellkite = s.find_on_battlefield(P0, &STEEL_HELLKITE).unwrap();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = attack(&s, P0, &[hellkite], P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    assert_eq!(s.player(P1).life, 15);
    let s =
        resolve_top(&activate_x(&s, P0, hellkite, 2, vec![], Payment::tap(&mountains), 2).unwrap());
    assert!(
        s.find_on_battlefield(P1, &BEAR_CUB).is_none(),
        "mana value 2"
    );
    assert!(
        s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_some(),
        "mana value 1"
    );

    // Redcap Gutter-Dweller's Rats can't block.
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN; 4])
        .hand(P0, &[REDCAP_GUTTER_DWELLER])
        .battlefield(P1, &[BEAR_CUB])
        .library(P0, &[PLAINS; 3])
        .library(P1, &[PLAINS; 3])
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = resolve_top(&cast(
        &s,
        P0,
        &REDCAP_GUTTER_DWELLER,
        vec![],
        Payment::tap(&mountains),
    ));
    let s = resolve_top(&s); // the enters trigger: two Rats
    let rats: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Rat Token" && o.controller == P0)
        .map(|o| o.id)
        .collect();
    assert_eq!(rats.len(), 2);
    let redcap = s.find_on_battlefield(P0, &REDCAP_GUTTER_DWELLER).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.pending == Some(Decision::DeclareAttackers { player: P1 })
    });
    let s = attack(&s, P1, &[bear], P0);
    let s = advance_until(&s, |s| s.pending == Some(Decision::declare_blockers(P0)));
    let block = |blocker: ObjectId| {
        apply(
            &s,
            GameAction::declare_blockers(
                P0,
                vec![BlockDeclaration {
                    blocker,
                    attacker: bear,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(
        matches!(block(rats[0]), Err(InvalidAction::IllegalBlocker { .. })),
        "a Rat can't block"
    );
    assert!(block(redcap).is_ok(), "the Redcap itself can");
}
