//! Planeswalkers: loyalty abilities, damage to planeswalkers, attacking
//! them, loyalty triggers and the legend rule.

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

fn loyalty(s: &GameState, pw: ObjectId) -> u32 {
    s.object(pw).unwrap().counter(&CounterKind::Loyalty)
}

/// Declares `attackers` against the given target, from a position where
/// attackers are being declared.
fn attack_at(s: &GameState, player: PlayerId, attackers: &[(ObjectId, AttackTarget)]) -> GameState {
    let s = advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    apply(
        &s,
        GameAction::declare_attackers(
            player,
            attackers
                .iter()
                .map(|(attacker, target)| AttackDeclaration {
                    attacker: *attacker,
                    target: *target,
                })
                .collect(),
        )
        .build(),
        &ApplyFlags::NONE,
    )
    .unwrap()
}

#[test]
fn damage_removes_loyalty_and_zero_loyalty_dies() {
    // Rules 120.3c / 306.8 and 704.5i: Lightning Bolt to a 3-loyalty Kaito.
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN])
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P1, &[KAITO_CUNNING_INFILTRATOR])
        .build();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let kaito = s
        .find_on_battlefield(P1, &KAITO_CUNNING_INFILTRATOR)
        .unwrap();
    assert_eq!(
        loyalty(&s, kaito),
        3,
        "enters with printed loyalty (306.5b)"
    );

    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(kaito)],
        Payment::tap(&[mountain]),
    ));
    assert!(s.object(kaito).is_none(), "0 loyalty: to the graveyard");
    assert!(
        s.find_in_graveyard(P1, &KAITO_CUNNING_INFILTRATOR)
            .is_some()
    );
    assert_eq!(
        s.player(P1).life,
        20,
        "damage to a planeswalker isn't life loss"
    );

    // Nonlethal damage leaves the rest of the loyalty.
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN])
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P1, &[AJANI_CALLER_OF_THE_PRIDE])
        .build();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let ajani = s
        .find_on_battlefield(P1, &AJANI_CALLER_OF_THE_PRIDE)
        .unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(ajani)],
        Payment::tap(&[mountain]),
    ));
    assert_eq!(loyalty(&s, ajani), 1);
}

#[test]
fn attacking_a_planeswalker_deals_combat_damage_to_it() {
    // Rules 508.1b, 506.4d, 120.3c.
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .battlefield(P1, &[AJANI_CALLER_OF_THE_PRIDE])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let ajani = s
        .find_on_battlefield(P1, &AJANI_CALLER_OF_THE_PRIDE)
        .unwrap();
    let s = attack_at(
        &s,
        P0,
        &[
            (bear, AttackTarget::Planeswalker(ajani)),
            (lions, AttackTarget::Player(P1)),
        ],
    );
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(loyalty(&s, ajani), 2, "Bear Cub's 2 damage");
    assert_eq!(s.player(P1).life, 18, "Savannah Lions hit the player");

    // Can't attack your own planeswalker.
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, AJANI_CALLER_OF_THE_PRIDE])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let ajani = s
        .find_on_battlefield(P0, &AJANI_CALLER_OF_THE_PRIDE)
        .unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_attackers(
                P0,
                vec![AttackDeclaration {
                    attacker: bear,
                    target: AttackTarget::Planeswalker(ajani),
                }]
            )
            .build(),
            &ApplyFlags::NONE,
        )
        .is_err()
    );
}

#[test]
fn kaito_gains_loyalty_when_a_creature_connects() {
    let s = Scenario::new()
        .battlefield(P0, &[KAITO_CUNNING_INFILTRATOR, BEAR_CUB])
        .build();
    let kaito = s
        .find_on_battlefield(P0, &KAITO_CUNNING_INFILTRATOR)
        .unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack_at(&s, P0, &[(bear, AttackTarget::Player(P1))]);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(loyalty(&s, kaito), 4);
    assert_eq!(s.player(P1).life, 18);
}

#[test]
fn loyalty_abilities_only_in_your_main_phase_with_an_empty_stack() {
    // Rule 606.3: not on the opponent's turn.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[AJANI_CALLER_OF_THE_PRIDE, BEAR_CUB])
        .build();
    let ajani = s
        .find_on_battlefield(P0, &AJANI_CALLER_OF_THE_PRIDE)
        .unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    assert_eq!(s.priority, Some(P0));
    assert!(
        activate(
            &s,
            P0,
            ajani,
            0,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err(),
        "not P0's turn"
    );

    // Minus abilities that take it to exactly 0 are allowed; it then dies
    // (704.5i) while the ability still resolves.
    let s = Scenario::new()
        .battlefield(P0, &[KAITO_CUNNING_INFILTRATOR])
        .build();
    let kaito = s
        .find_on_battlefield(P0, &KAITO_CUNNING_INFILTRATOR)
        .unwrap();
    // Kaito: 0 = the combat-damage trigger, 1 = +1, 2 = −2, 3 = −9.
    let s = activate(&s, P0, kaito, 2, vec![], Payment::from_pool()).unwrap();
    assert_eq!(loyalty(&s, kaito), 1);
    let s = resolve_top(&s);
    let ninjas = s
        .battlefield
        .iter()
        .filter(|id| {
            let o = s.object(**id).unwrap();
            o.card.is_token && o.card.name == "Ninja Token"
        })
        .count();
    assert_eq!(ninjas, 1);
}

#[test]
fn legend_rule_between_two_planeswalkers() {
    // Rule 704.5j.
    let s = Scenario::new()
        .battlefield(P0, &[AJANI_CALLER_OF_THE_PRIDE, PLAINS, PLAINS, PLAINS])
        .hand(P0, &[AJANI_CALLER_OF_THE_PRIDE])
        .build();
    let old = s
        .find_on_battlefield(P0, &AJANI_CALLER_OF_THE_PRIDE)
        .unwrap();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &AJANI_CALLER_OF_THE_PRIDE,
        vec![],
        Payment::tap(&plains),
    ));
    let candidates = match &s.pending {
        Some(Decision::LegendRule { candidates, .. }) => candidates.clone(),
        other => panic!("expected the legend rule, got {other:?}"),
    };
    assert_eq!(candidates.len(), 2);
    let new = *candidates.iter().find(|c| **c != old).unwrap();
    let s = choose(&s, P0, vec![new]);
    assert!(s.object(old).is_none());
    assert_eq!(loyalty(&s, new), 4);
    assert!(
        s.find_in_graveyard(P0, &AJANI_CALLER_OF_THE_PRIDE)
            .is_some()
    );
}

#[test]
fn liliana_minus_four_each_player_sacrifices_two_and_draws() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                LILIANA_DREADHORDE_GENERAL,
                BEAR_CUB,
                SAVANNAH_LIONS,
                LLANOWAR_ELVES,
            ],
        )
        .library(P0, &[FOREST, FOREST, FOREST])
        .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS])
        .build();
    let liliana = s
        .find_on_battlefield(P0, &LILIANA_DREADHORDE_GENERAL)
        .unwrap();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    // Liliana: 0 = the dies trigger, 1 = +1, 2 = −4, 3 = −9.
    let mut s = resolve_top(&activate(&s, P0, liliana, 2, vec![], Payment::from_pool()).unwrap());
    assert_eq!(loyalty(&s, liliana), 2);
    // Each player chooses two of their creatures (P0 keeps the elves).
    while let Some(Decision::EffectChoice { player, .. }) = s.pending.clone() {
        let mine: Vec<ObjectId> = s
            .battlefield
            .iter()
            .copied()
            .filter(|id| {
                let o = s.object(*id).unwrap();
                o.controller == player && s.is_creature(*id) && *id != elves
            })
            .take(2)
            .collect();
        s = choose(&s, player, mine);
    }
    assert_eq!(s.find_all_on_battlefield(P1, &BEAR_CUB).len(), 0);
    assert_eq!(s.find_all_on_battlefield(P1, &SAVANNAH_LIONS).len(), 0);
    assert!(s.object(elves).is_some(), "P0 chose which two");
    // Two "whenever a creature you control dies" triggers: draw two.
    let hand = s.player(P0).hand.len();
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P0).hand.len(), hand + 2);
}

#[test]
fn chandra_plus_two_adds_mana_and_lets_you_play_an_exiled_card() {
    let s = Scenario::new()
        .battlefield(P0, &[CHANDRA_FLAMESHAPER])
        .library(P0, &[BURST_LIGHTNING, MOUNTAIN, BEAR_CUB])
        .build();
    let chandra = s.find_on_battlefield(P0, &CHANDRA_FLAMESHAPER).unwrap();
    let s = activate(&s, P0, chandra, 0, vec![], Payment::from_pool()).unwrap();
    assert_eq!(loyalty(&s, chandra), 8);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).library.len(), 0, "top three exiled");
    // Choose Burst Lightning among the exiled cards.
    let bolt = exiled(&s, &BURST_LIGHTNING);
    let s = match &s.pending {
        Some(Decision::EffectChoice { .. }) => choose(&s, P0, vec![bolt]),
        None => s,
        other => panic!("unexpected {other:?}"),
    };
    // It stays in exile but may be cast this turn with the {R}{R}{R}.
    let bolt = exiled(&s, &BURST_LIGHTNING);
    let s = resolve_top(
        &cast_from(&s, P0, bolt, vec![Target::Player(P1)], Payment::from_pool()).unwrap(),
    );
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).mana_pool.total(), 2, "{{R}}{{R}} left over");
    // The other exiled cards can't be played.
    let mountain = exiled(&s, &MOUNTAIN);
    assert!(
        apply(
            &s,
            GameAction::play_land(P0, mountain).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

/// Rules 614.1a / 120.3c: "if damage dealt to a planeswalker ... would
/// result in all loyalty counters on it being removed, instead all but one
/// of those counters are removed" (Deification, Jace chosen, while its
/// controller controls a creature): the damage is dealt in full, the
/// planeswalker keeps one loyalty counter; less damage removes counters as
/// usual; without a creature, or for another type, it's all removed.
#[test]
fn damage_that_would_remove_all_loyalty_leaves_one_counter() {
    let ajani = || {
        CardDefinition::planeswalker(
            OracleId::new("test-ajani"),
            "Test Ajani",
            "{2}{W}",
            "Ajani",
            3,
        )
    };
    let position = |creature: bool| {
        let mut sc = Scenario::new()
            .permanent(P0, test_jace())
            .permanent(P0, ajani())
            .hand(P0, &[DEIFICATION, LIGHTNING_BOLT, SHOCK])
            .mana(P0, ManaType::White, 2)
            .mana(P0, ManaType::Red, 2);
        if creature {
            sc = sc.battlefield(P0, &[BEAR_CUB]);
        }
        let s = sc.build();
        let s = resolve_top(&cast(&s, P0, &DEIFICATION, vec![], Payment::from_pool()));
        name(&s, P0, "Jace")
    };
    let s = position(true);
    let jace = s.find_on_battlefield_named(P0, "Test Jace").unwrap();
    let ajani = s.find_on_battlefield_named(P0, "Test Ajani").unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(jace)],
        Payment::from_pool(),
    ));
    assert_eq!(
        loyalty(&s, jace),
        1,
        "3 damage to a 3-loyalty Jace leaves one"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(ajani)],
        Payment::from_pool(),
    ));
    assert_eq!(loyalty(&s, ajani), 1, "2 from 3 as usual");

    // Another type: all removed.
    let s = position(true);
    let ajani = s.find_on_battlefield_named(P0, "Test Ajani").unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(ajani)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield_named(P0, "Test Ajani").is_none());

    // No creature: all removed.
    let s = position(false);
    let jace = s.find_on_battlefield_named(P0, "Test Jace").unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(jace)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield_named(P0, "Test Jace").is_none());
}
