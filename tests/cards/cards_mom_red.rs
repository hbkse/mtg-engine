//! Behaviour tests for the red March of the Machine (MOM) cards, each
//! checked against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn defense(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::defense())
}

const SHOCK: OracleId = OracleId::from_static("test-mom-shock");

/// "Test Shock" {0}: deals 2 damage to any target.
fn shock() -> CardDefinition {
    CardDefinition::instant(SHOCK, "Test Shock", "{0}").spell(
        vec![TargetSpec::any_target()],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Target(0),
            amount: Amount::Fixed(2),
        },
    )
}

/// Invasion of Karsus: "When this Siege enters, it deals 3 damage to each
/// creature and each planeswalker." Battles aren't dealt any.
#[test]
fn invasion_of_karsus_deals_three_to_each_creature_and_planeswalker() {
    let s = Scenario::new()
        .hand(P0, &[INVASION_OF_KARSUS_REFRACTION_ELEMENTAL])
        .battlefield(P1, &[INVASION_OF_DOMINARIA_SERRA_FAITHKEEPER])
        .permanent(
            P1,
            CardDefinition::creature(
                OracleId::from_static("test-mom-bear"),
                "Test Bear",
                "{1}",
                &["Bear"],
                2,
                2,
            ),
        )
        .permanent(
            P0,
            CardDefinition::creature(
                OracleId::from_static("test-mom-wall"),
                "Test Wall",
                "{1}",
                &["Wall"],
                0,
                4,
            ),
        )
        .permanent(P1, test_jace())
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = try_cast(
        &s,
        P0,
        &INVASION_OF_KARSUS_REFRACTION_ELEMENTAL,
        vec![],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    assert!(
        s.find_on_battlefield(P1, &OracleId::from_static("test-mom-bear"))
            .is_none()
    );
    let wall = s
        .find_on_battlefield(P0, &OracleId::from_static("test-mom-wall"))
        .unwrap();
    assert_eq!(s.object(wall).unwrap().damage, 3);
    assert!(
        s.find_on_battlefield(P1, &OracleId::new("test-jace"))
            .is_none()
    );
    let other = s
        .find_on_battlefield(P1, &INVASION_OF_DOMINARIA_SERRA_FAITHKEEPER)
        .unwrap();
    assert_eq!(defense(&s, other), 5);
}

/// Refraction Elemental: "Whenever you cast a spell, this creature deals 2
/// damage to each opponent."
#[test]
fn refraction_elemental_pings_each_opponent_on_each_spell() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[INVASION_OF_KARSUS_REFRACTION_ELEMENTAL])
        .card_in_hand(P0, shock())
        .build();
    let s = try_cast(&s, P0, &SHOCK, vec![Target::Player(P1)], Payment::default()).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 16);
}

/// Invasion of Regatha: "it deals 4 damage to another target battle or
/// opponent and 1 damage to up to one target creature." Not itself.
#[test]
fn invasion_of_regatha_damages_another_battle_or_an_opponent() {
    let s = Scenario::new()
        .hand(P0, &[INVASION_OF_REGATHA_DISCIPLES_OF_THE_INFERNO])
        .battlefield(P1, &[INVASION_OF_DOMINARIA_SERRA_FAITHKEEPER])
        .permanent(
            P1,
            CardDefinition::creature(
                OracleId::from_static("test-mom-bear"),
                "Test Bear",
                "{1}",
                &["Bear"],
                1,
                1,
            ),
        )
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = try_cast(
        &s,
        P0,
        &INVASION_OF_REGATHA_DISCIPLES_OF_THE_INFERNO,
        vec![],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    let me = s
        .find_on_battlefield(P0, &INVASION_OF_REGATHA_DISCIPLES_OF_THE_INFERNO)
        .unwrap();
    let other = s
        .find_on_battlefield(P1, &INVASION_OF_DOMINARIA_SERRA_FAITHKEEPER)
        .unwrap();
    let bear = s
        .find_on_battlefield(P1, &OracleId::from_static("test-mom-bear"))
        .unwrap();
    // "Another": not itself.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(me), Target::Unchosen],
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose_targets(&s, P0, vec![Target::Object(other), Target::Object(bear)]);
    let s = resolve_top(&s);
    assert_eq!(defense(&s, other), 1);
    assert!(
        s.find_on_battlefield(P1, &OracleId::from_static("test-mom-bear"))
            .is_none()
    );
}

/// Disciples of the Inferno: "If a noncreature source you control would
/// deal damage to a creature, battle, or opponent, it deals that much
/// damage plus 2 instead." Not to you.
#[test]
fn disciples_of_the_inferno_adds_two_to_creatures_battles_and_opponents() {
    let build = || {
        Scenario::new()
            .battlefield_transformed(P0, &[INVASION_OF_REGATHA_DISCIPLES_OF_THE_INFERNO])
            .battlefield(P0, &[INVASION_OF_DOMINARIA_SERRA_FAITHKEEPER])
            .card_in_hand(P0, shock())
            .build()
    };
    // An opponent: 4.
    let s = build();
    let s = try_cast(&s, P0, &SHOCK, vec![Target::Player(P1)], Payment::default()).unwrap();
    // Prowess, then the spell.
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P1).life, 16);
    // A battle (your own Siege): 4 defense counters removed.
    let s = build();
    let b = s
        .find_on_battlefield(P0, &INVASION_OF_DOMINARIA_SERRA_FAITHKEEPER)
        .unwrap();
    let s = try_cast(&s, P0, &SHOCK, vec![Target::Object(b)], Payment::default()).unwrap();
    // Prowess, then the spell.
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(defense(&s, b), 1);
    // A creature (its own, grown to 5/5 by prowess): 4 damage.
    let s = build();
    let disciples = s
        .find_on_battlefield(P0, &INVASION_OF_REGATHA_DISCIPLES_OF_THE_INFERNO)
        .unwrap();
    let s = try_cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(disciples)],
        Payment::default(),
    )
    .unwrap();
    // Prowess, then the spell.
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.object(disciples).unwrap().damage, 4);
    // Yourself: just 2.
    let s = build();
    let s = try_cast(&s, P0, &SHOCK, vec![Target::Player(P0)], Payment::default()).unwrap();
    // Prowess, then the spell.
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P0).life, 18);
}

/// Disciples of the Inferno: a creature source isn't affected.
#[test]
fn disciples_of_the_inferno_ignores_creature_sources() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[INVASION_OF_REGATHA_DISCIPLES_OF_THE_INFERNO])
        .step(Step::DeclareAttackers)
        .build();
    let disciples = s
        .find_on_battlefield(P0, &INVASION_OF_REGATHA_DISCIPLES_OF_THE_INFERNO)
        .unwrap();
    let s = attack(&s, P0, &[disciples], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::CombatDamage);
    assert_eq!(s.player(P1).life, 16);
}

/// Thrashing Frontliner: "Whenever this creature attacks a battle, it gets
/// +1/+1 until end of turn." Not when it attacks a player.
#[test]
fn thrashing_frontliner_grows_attacking_a_battle() {
    let build = || {
        Scenario::new()
            .battlefield(
                P0,
                &[
                    THRASHING_FRONTLINER,
                    INVASION_OF_DOMINARIA_SERRA_FAITHKEEPER,
                ],
            )
            .step(Step::DeclareAttackers)
            .build()
    };
    let s = build();
    let f = s.find_on_battlefield(P0, &THRASHING_FRONTLINER).unwrap();
    let b = s
        .find_on_battlefield(P0, &INVASION_OF_DOMINARIA_SERRA_FAITHKEEPER)
        .unwrap();
    let s = act(
        &s,
        GameAction::declare_attackers(
            P0,
            vec![AttackDeclaration {
                attacker: f,
                target: AttackTarget::Battle(b),
            }],
        )
        .build(),
    );
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.power(f), Some(3));

    let s = build();
    let f = s.find_on_battlefield(P0, &THRASHING_FRONTLINER).unwrap();
    let s = attack(&s, P0, &[f], P1);
    assert!(s.stack.is_empty());
    assert_eq!(s.power(f), Some(2));
}

/// Rampaging Raptor: "Whenever this creature deals combat damage to an
/// opponent, it deals that much damage to target planeswalker that player
/// controls or battle that player protects." The battle that opponent
/// protects (a Siege the Raptor's controller controls) and their
/// planeswalker may be targeted; the controller's own planeswalker may not.
#[test]
fn rampaging_raptor_hits_a_planeswalker_or_battle_of_that_player() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[RAMPAGING_RAPTOR, INVASION_OF_DOMINARIA_SERRA_FAITHKEEPER],
        )
        .permanent(P0, test_jace())
        .permanent(P1, test_jace())
        .build();
    let raptor = s.find_on_battlefield(P0, &RAMPAGING_RAPTOR).unwrap();
    let battle = s
        .find_on_battlefield(P0, &INVASION_OF_DOMINARIA_SERRA_FAITHKEEPER)
        .unwrap();
    let jace = |p: PlayerId| {
        s.permanents()
            .find(|o| o.controller == p && o.card.name == "Test Jace")
            .unwrap()
            .id
    };
    let (mine, theirs) = (jace(P0), jace(P1));
    let before = defense(&s, battle);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[raptor], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    assert_eq!(s.player(P1).life, 16);
    let pick = |t: ObjectId| {
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(t)],
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(pick(mine).is_err(), "not that player's planeswalker");
    assert!(pick(theirs).is_ok());
    let s = resolve_top(&pick(battle).unwrap());
    assert_eq!(defense(&s, battle), before - 4);
}

/// Etali, Primal Conqueror: "When Etali enters, each player exiles cards
/// from the top of their library until they exile a nonland card. You may
/// cast any number of spells from among the nonland cards exiled this way
/// without paying their mana costs." Both players' nonland cards are
/// offered; the lands are not.
#[test]
fn etali_primal_conqueror_casts_each_players_exiled_nonland_card() {
    let s = Scenario::new()
        .hand(P0, &[ETALI_PRIMAL_CONQUEROR_ETALI_PRIMAL_SICKNESS])
        .library(P0, &[MOUNTAIN, BEAR_CUB, MOUNTAIN])
        .library(P1, &[LIGHTNING_BOLT, FOREST])
        .mana(P0, ManaType::Red, 7)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ETALI_PRIMAL_CONQUEROR_ETALI_PRIMAL_SICKNESS,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(
        s.exile.len(),
        3,
        "Mountain and Bear Cub, then Lightning Bolt"
    );
    assert_eq!(s.player(P0).library.len(), 1);
    assert_eq!(s.player(P1).library.len(), 1);
    let bear = exiled(&s, &BEAR_CUB);
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    let mountain = exiled(&s, &MOUNTAIN);
    assert!(cast_from(&s, P0, mountain, vec![], free()).is_err());
    // Cast one at a time while the trigger resolves (rule 608.2g).
    let s = cast_from(&s, P0, bolt, vec![Target::Player(P1)], free()).unwrap();
    let s = cast_from(&s, P0, bear, vec![], free()).unwrap();
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P1).life, 17);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

/// Etali, Primal Sickness: "Whenever Etali deals combat damage to a
/// player, they get that many poison counters."
#[test]
fn etali_primal_sickness_gives_that_many_poison_counters() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[ETALI_PRIMAL_CONQUEROR_ETALI_PRIMAL_SICKNESS])
        .life(P1, 40)
        .step(Step::DeclareAttackers)
        .build();
    let etali = s
        .find_on_battlefield(P0, &ETALI_PRIMAL_CONQUEROR_ETALI_PRIMAL_SICKNESS)
        .unwrap();
    assert!(s.has_keyword(etali, Keyword::Indestructible));
    let s = attack(&s, P0, &[etali], P1);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).poison(), 11);
    assert_eq!(s.player(P1).life, 29);
}

/// Etali, Primal Conqueror: "{9}{G/P}: Transform Etali. Activate only as a
/// sorcery." — paying 2 life for the Phyrexian green.
#[test]
fn etali_primal_conqueror_transforms_paying_life() {
    let s = Scenario::new()
        .battlefield(P0, &[ETALI_PRIMAL_CONQUEROR_ETALI_PRIMAL_SICKNESS])
        .mana(P0, ManaType::Red, 9)
        .build();
    let etali = s
        .find_on_battlefield(P0, &ETALI_PRIMAL_CONQUEROR_ETALI_PRIMAL_SICKNESS)
        .unwrap();
    let index = ability_index(&s, etali, "Transform Etali");
    let s = activate(
        &s,
        P0,
        etali,
        index,
        vec![],
        Payment {
            phyrexian_life: 1,
            ..Payment::from_pool()
        },
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(face_name(&s, etali), "Etali, Primal Sickness");
    assert_eq!(s.player(P0).life, 18);
}

/// Answers a trigger's target choice with P1, if one is asked.
fn target_p1(s: &GameState) -> GameState {
    match s.pending {
        Some(Decision::TriggerTargets { .. }) => choose_targets(s, P0, vec![Target::Player(P1)]),
        _ => s.clone(),
    }
}

/// Urabrask: "Whenever you cast an instant or sorcery spell, Urabrask
/// deals 1 damage to target opponent. Add {R}." After three such spells,
/// "{R}: Exile Urabrask, then return it to the battlefield transformed" —
/// The Great Work, whose chapter I "deals 3 damage to target opponent and
/// each creature they control".
#[test]
fn urabrask_pings_adds_red_and_transforms_after_three_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[URABRASK_THE_GREAT_WORK])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let urabrask = s.find_on_battlefield(P0, &URABRASK_THE_GREAT_WORK).unwrap();
    let index = ability_index(&s, urabrask, "Exile Urabrask");
    assert!(activate(&s, P0, urabrask, index, vec![], Payment::from_pool()).is_err());
    let mut s = s;
    for n in 1..=3 {
        s = target_p1(&cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        ));
        s = resolve_top(&resolve_top(&s));
        assert_eq!(
            s.player(P1).life,
            20 - 4 * n,
            "1 from Urabrask, 3 from the Bolt"
        );
        assert_eq!(
            s.player(P0).mana_pool.get(ManaType::Red),
            1,
            "the trigger's {{R}} pays the next Bolt"
        );
    }
    let s = activate(&s, P0, urabrask, index, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    let work = s.find_on_battlefield(P0, &URABRASK_THE_GREAT_WORK).unwrap();
    assert_eq!(face_name(&s, work), "The Great Work");
    let s = resolve_top(&target_p1(&s));
    assert_eq!(s.player(P1).life, 5);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
}

/// The Great Work III: "Until end of turn, you may cast instant and sorcery
/// spells from any graveyard. If a spell cast this way would be put into a
/// graveyard, exile it instead. Exile this Saga, then return it to the
/// battlefield (front face up)."
#[test]
fn the_great_work_three_casts_from_graveyards_and_returns_urabrask() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[URABRASK_THE_GREAT_WORK])
        // With the one it enters with, two lore counters.
        .counters(P0, &URABRASK_THE_GREAT_WORK, CounterKind::lore(), 1)
        .graveyard(P1, &[LIGHTNING_BOLT])
        .library(P0, &[MOUNTAIN])
        .step(Step::Upkeep)
        .build();
    let work = s.find_on_battlefield(P0, &URABRASK_THE_GREAT_WORK).unwrap();
    assert_eq!(s.object(work).unwrap().counter(&CounterKind::lore()), 2);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PrecombatMain && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    let urabrask = s.find_on_battlefield(P0, &URABRASK_THE_GREAT_WORK).unwrap();
    assert_eq!(face_name(&s, urabrask), "Urabrask");
    let s = Scenario::new().mana(P0, ManaType::Red, 1).add_to(&s);
    let bolt = s.find_in_graveyard(P1, &LIGHTNING_BOLT).unwrap();
    let s = target_p1(
        &cast_from(&s, P0, bolt, vec![Target::Player(P1)], Payment::from_pool()).unwrap(),
    );
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P1).life, 16, "the Bolt and Urabrask's trigger");
    exiled(&s, &LIGHTNING_BOLT);
}

/// Chandra, Hope's Beacon: "Whenever you cast an instant or sorcery spell,
/// copy it. ... This ability triggers only once each turn."
#[test]
fn chandra_hopes_beacon_copies_the_first_instant_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[CHANDRA_HOPES_BEACON])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P1).life, 14);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1, "no second trigger this turn");
}

/// Chandra, Hope's Beacon +1: "Exile the top five cards of your library.
/// Until the end of your next turn, you may cast an instant or sorcery
/// spell from among those exiled cards."
#[test]
fn chandra_hopes_beacon_plus_one_casts_one_instant_or_sorcery() {
    let s = Scenario::new()
        .battlefield(P0, &[CHANDRA_HOPES_BEACON])
        .library(
            P0,
            &[LIGHTNING_BOLT, BEAR_CUB, LIGHTNING_BOLT, MOUNTAIN, MOUNTAIN],
        )
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Green, 2)
        .build();
    let chandra = s.find_on_battlefield(P0, &CHANDRA_HOPES_BEACON).unwrap();
    let plus_one = ability_index(&s, chandra, "+1:");
    let s = resolve_top(&activate(&s, P0, chandra, plus_one, vec![], Payment::default()).unwrap());
    assert_eq!(s.exile.len(), 5);
    let cub = exiled(&s, &BEAR_CUB);
    assert!(cast_from(&s, P0, cub, vec![], Payment::from_pool()).is_err());
    let bolts: Vec<ObjectId> = s
        .exile
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.name == "Lightning Bolt")
        .collect();
    let s = cast_from(
        &s,
        P0,
        bolts[0],
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )
    .unwrap();
    assert!(
        cast_from(
            &s,
            P0,
            bolts[1],
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err(),
        "only one"
    );
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn sacrificing(id: ObjectId) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..Payment::from_pool()
    }
}

/// Declares `attacker` attacking the battle `battle`.
fn attack_battle(s: &GameState, attacker: ObjectId, battle: ObjectId) -> GameState {
    act(
        s,
        GameAction::declare_attackers(
            P0,
            vec![AttackDeclaration {
                attacker,
                target: AttackTarget::Battle(battle),
            }],
        )
        .build(),
    )
}

/// Akki Scrapchomper: "{1}{R}, {T}, Sacrifice an artifact or land: Draw a
/// card." A creature isn't an artifact or a land.
#[test]
fn akki_scrapchomper_sacrifices_an_artifact_or_land_to_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[AKKI_SCRAPCHOMPER, MOUNTAIN, GRIZZLY_BEARS])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Red, 2)
        .build();
    let akki = s.find_on_battlefield(P0, &AKKI_SCRAPCHOMPER).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, akki, "Sacrifice an artifact or land");
    assert!(activate(&s, P0, akki, i, vec![], sacrificing(bears)).is_err());
    let s = resolve_top(&activate(&s, P0, akki, i, vec![], sacrificing(mountain)).unwrap());
    assert!(s.find_on_battlefield(P0, &MOUNTAIN).is_none());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Beamtown Beatstick: "Equipped creature gets +1/+0 and has menace.
/// Whenever equipped creature deals combat damage to a player or battle,
/// create a Treasure token."
#[test]
fn beamtown_beatstick_makes_a_treasure_on_combat_damage_to_a_player() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &BEAMTOWN_BEATSTICK, P0, &GRIZZLY_BEARS)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.power(bears), Some(3));
    assert!(s.has_keyword(bears, Keyword::Menace));
    let s = hit_unblocked(&s, bears);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
    assert!(s.find_on_battlefield_named(P0, "Treasure Token").is_some());
}

#[test]
fn beamtown_beatstick_makes_a_treasure_on_combat_damage_to_a_battle() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[GRIZZLY_BEARS, INVASION_OF_DOMINARIA_SERRA_FAITHKEEPER],
        )
        .attached(P0, &BEAMTOWN_BEATSTICK, P0, &GRIZZLY_BEARS)
        .step(Step::DeclareAttackers)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let battle = s
        .find_on_battlefield(P0, &INVASION_OF_DOMINARIA_SERRA_FAITHKEEPER)
        .unwrap();
    let before = defense(&s, battle);
    let s = attack_battle(&s, bears, battle);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(defense(&s, battle), before - 3);
    assert!(s.find_on_battlefield_named(P0, "Treasure Token").is_some());
}

/// Bloodfeather Phoenix: "Whenever an instant or sorcery spell you control
/// deals damage to an opponent or battle, you may pay {R}. If you do, return
/// this card from your graveyard to the battlefield. It gains haste until
/// end of turn."
#[test]
fn bloodfeather_phoenix_returns_for_r_after_a_spell_damages_an_opponent() {
    let s = Scenario::new()
        .graveyard(P0, &[BLOODFEATHER_PHOENIX])
        .card_in_hand(P0, shock())
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::from_pool()));
    let phoenix = s.find_on_battlefield(P0, &BLOODFEATHER_PHOENIX).unwrap();
    assert!(s.has_keyword(phoenix, Keyword::Haste));
    assert!(s.has_keyword(phoenix, Keyword::Flying));
    assert!(s.find_in_graveyard(P0, &BLOODFEATHER_PHOENIX).is_none());
}

#[test]
fn bloodfeather_phoenix_stays_if_the_cost_is_declined_or_the_damage_isnt_from_a_spell() {
    let s = Scenario::new()
        .graveyard(P0, &[BLOODFEATHER_PHOENIX])
        .card_in_hand(P0, shock())
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    let s = pay(&s, P0, None);
    assert!(s.find_in_graveyard(P0, &BLOODFEATHER_PHOENIX).is_some());

    // Combat damage isn't an instant or sorcery spell.
    let s = Scenario::new()
        .graveyard(P0, &[BLOODFEATHER_PHOENIX])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = hit_unblocked(&s, bears);
    assert_eq!(s.player(P1).life, 18);
    assert!(s.pending.is_none() && s.stack.is_empty());
    assert!(s.find_in_graveyard(P0, &BLOODFEATHER_PHOENIX).is_some());
}

/// Bloodfeather Phoenix: "This creature can't block."
#[test]
fn bloodfeather_phoenix_cant_block() {
    let s = Scenario::new()
        .battlefield(P0, &[BLOODFEATHER_PHOENIX])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .build();
    let phoenix = s.find_on_battlefield(P0, &BLOODFEATHER_PHOENIX).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = act(
        &s,
        GameAction::declare_attackers(
            P1,
            vec![AttackDeclaration {
                attacker: bears,
                target: AttackTarget::Player(P0),
            }],
        )
        .build(),
    );
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let r = apply(
        &s,
        GameAction::declare_blockers(
            P0,
            vec![BlockDeclaration {
                blocker: phoenix,
                attacker: bears,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(r.is_err());
}

/// Burning Sun's Fury: "Up to two target creatures each get +2/+0 and gain
/// haste until end of turn."
#[test]
fn burning_suns_fury_pumps_up_to_two_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS, BEAR_CUB])
        .hand(P0, &[BURNING_SUNS_FURY])
        .mana(P0, ManaType::Red, 2)
        .build();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &BURNING_SUNS_FURY,
            vec![
                Target::Object(mine),
                Target::Object(theirs),
                Target::Object(cub)
            ],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &BURNING_SUNS_FURY,
        vec![Target::Object(mine), Target::Object(theirs)],
        Payment::from_pool(),
    ));
    for id in [mine, theirs] {
        assert_eq!(s.power(id), Some(4));
        assert!(s.has_keyword(id, Keyword::Haste));
    }
    assert_eq!(s.power(cub), Some(2));
}

/// City on Fire: "If a source you control would deal damage to a permanent
/// or player, it deals triple that damage instead."
#[test]
fn city_on_fire_triples_your_damage_but_not_the_opponents() {
    let s = Scenario::new()
        .battlefield(P0, &[CITY_ON_FIRE])
        .card_in_hand(P0, shock())
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 14);
    let s = Scenario::new()
        .battlefield(P0, &[CITY_ON_FIRE])
        .card_in_hand(P1, shock())
        .active_player(P1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 18);
}

/// Coming In Hot: "Target creature gets +1/+0 and gains first strike until
/// end of turn. Scry 1."
#[test]
fn coming_in_hot_pumps_gives_first_strike_and_scries() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[COMING_IN_HOT])
        .library(P0, &[FOREST, MOUNTAIN])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &COMING_IN_HOT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bears), Some(3));
    assert!(s.has_keyword(bears, Keyword::FirstStrike));
    let top = s.player(P0).library[0];
    let s = choose(&s, P0, vec![top]);
    assert_eq!(s.player(P0).library.last(), Some(&top));
}

/// Fearless Skald: "Backup 1" and double strike.
#[test]
fn fearless_skald_backs_up_another_creature_or_itself() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[FEARLESS_SKALD])
        .mana(P0, ManaType::Red, 5)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(&s, P0, &FEARLESS_SKALD, vec![], Payment::from_pool()));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(plus_counters(&s, bears), 1);
    assert!(s.has_keyword(bears, Keyword::DoubleStrike));
    let skald = s.find_on_battlefield(P0, &FEARLESS_SKALD).unwrap();
    assert_eq!(plus_counters(&s, skald), 0);

    let s = Scenario::new()
        .hand(P0, &[FEARLESS_SKALD])
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = resolve_top(&cast(&s, P0, &FEARLESS_SKALD, vec![], Payment::from_pool()));
    let skald = s.find_on_battlefield(P0, &FEARLESS_SKALD).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(skald)]));
    assert_eq!(plus_counters(&s, skald), 1);
    assert_eq!(s.power(skald), Some(4));
}

/// Furnace Gremlin: "{1}{R}: This creature gets +1/+0 until end of turn.
/// When this creature dies, incubate X, where X is its power."
#[test]
fn furnace_gremlin_pumps_and_incubates_its_power_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[FURNACE_GREMLIN])
        .card_in_hand(P0, shock())
        .mana(P0, ManaType::Red, 2)
        .build();
    let gremlin = s.find_on_battlefield(P0, &FURNACE_GREMLIN).unwrap();
    let i = ability_index(&s, gremlin, "+1/+0");
    let s = resolve_top(&activate(&s, P0, gremlin, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(gremlin), Some(2));
    // Two damage kills the 2-toughness Gremlin.
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(gremlin)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &FURNACE_GREMLIN).is_none());
    let s = resolve_top(&s);
    let incubator = s.find_on_battlefield_named(P0, "Incubator Token").unwrap();
    assert_eq!(plus_counters(&s, incubator), 2);
}

/// Furnace Host Charger: "Haste. Mountaincycling {2}".
#[test]
fn furnace_host_charger_has_haste_and_mountaincycling() {
    let s = Scenario::new()
        .hand(P0, &[FURNACE_HOST_CHARGER])
        .library(P0, &[FOREST, MOUNTAIN])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let charger = s.find_in_hand(P0, &FURNACE_HOST_CHARGER).unwrap();
    let i = ability_index(&s, charger, "cycling");
    let s = resolve_top(&activate(&s, P0, charger, i, vec![], Payment::from_pool()).unwrap());
    let mountain = find_in_library(&s, P0, &MOUNTAIN).unwrap();
    let s = choose(&s, P0, vec![mountain]);
    assert!(s.find_in_graveyard(P0, &FURNACE_HOST_CHARGER).is_some());
    assert!(s.find_in_hand(P0, &MOUNTAIN).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_none());

    let s = Scenario::new()
        .battlefield(P0, &[FURNACE_HOST_CHARGER])
        .build();
    let charger = s.find_on_battlefield(P0, &FURNACE_HOST_CHARGER).unwrap();
    assert!(s.has_keyword(charger, Keyword::Haste));
}

/// Furnace Reins: "Gain control of target creature until end of turn. Untap
/// that creature. Until end of turn, it gains haste and 'Whenever this
/// creature deals combat damage to a player or battle, create a Treasure
/// token.'"
#[test]
fn furnace_reins_steals_untaps_and_makes_treasure_on_damage() {
    let s = Scenario::new()
        .hand(P0, &[FURNACE_REINS])
        .battlefield_tapped(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 3)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FURNACE_REINS,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(!s.object(bears).unwrap().tapped);
    assert!(s.has_keyword(bears, Keyword::Haste));
    let s = hit_unblocked(&s, bears);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
    assert!(s.find_on_battlefield_named(P0, "Treasure Token").is_some());
}

/// Hangar Scrounger: "Backup 1. Whenever this creature becomes tapped, you
/// may discard a card. If you do, draw a card."
#[test]
fn hangar_scrounger_backs_up_the_tapped_trigger() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[HANGAR_SCROUNGER, BEAR_CUB])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HANGAR_SCROUNGER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(plus_counters(&s, bears), 1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears], P1);
    let s = resolve_top(&s);
    let cub = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let s = choose(&s, P0, vec![cub]);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Harried Artisan: "{3}{W/P}: Transform this creature." Phyrexian Skyflayer
/// has flying and haste.
#[test]
fn harried_artisan_transforms_into_phyrexian_skyflayer() {
    let s = Scenario::new()
        .battlefield(P0, &[HARRIED_ARTISAN_PHYREXIAN_SKYFLAYER])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let artisan = s
        .find_on_battlefield(P0, &HARRIED_ARTISAN_PHYREXIAN_SKYFLAYER)
        .unwrap();
    assert!(s.has_keyword(artisan, Keyword::Haste));
    let i = ability_index(&s, artisan, "Transform this creature");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            artisan,
            i,
            vec![],
            Payment {
                phyrexian_life: 1,
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!(face_name(&s, artisan), "Phyrexian Skyflayer");
    assert_eq!((s.power(artisan), s.toughness(artisan)), (Some(3), Some(4)));
    assert!(s.has_keyword(artisan, Keyword::Flying));
    assert_eq!(s.player(P0).life, 18);
}

/// Into the Fire: "Choose one — • Into the Fire deals 2 damage to each
/// creature, planeswalker, and battle. • Put any number of cards from your
/// hand on the bottom of your library, then draw that many cards plus one."
#[test]
fn into_the_fire_deals_two_to_creatures_planeswalkers_and_battles() {
    let s = Scenario::new()
        .hand(P0, &[INTO_THE_FIRE])
        .battlefield(
            P1,
            &[GRIZZLY_BEARS, INVASION_OF_DOMINARIA_SERRA_FAITHKEEPER],
        )
        .battlefield(P0, &[WALL_OF_FIRE])
        .permanent(P1, test_jace())
        .mana(P0, ManaType::Red, 3)
        .build();
    let battle = s
        .find_on_battlefield(P1, &INVASION_OF_DOMINARIA_SERRA_FAITHKEEPER)
        .unwrap();
    let before = defense(&s, battle);
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &INTO_THE_FIRE,
        vec![],
        Payment::from_pool(),
        Some(0),
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(defense(&s, battle), before - 2);
    let wall = s.find_on_battlefield(P0, &WALL_OF_FIRE).unwrap();
    assert_eq!(s.object(wall).unwrap().damage, 2);
    let jace = s
        .find_on_battlefield(P1, &OracleId::new("test-jace"))
        .unwrap();
    assert_eq!(s.object(jace).unwrap().counter(&CounterKind::Loyalty), 1);
}

#[test]
fn into_the_fire_cycles_any_number_of_cards_and_draws_one_more() {
    let s = Scenario::new()
        .hand(
            P0,
            &[INTO_THE_FIRE, GRIZZLY_BEARS, BEAR_CUB, LIGHTNING_BOLT],
        )
        .library(P0, &[FOREST, MOUNTAIN, ISLAND])
        .mana(P0, ManaType::Red, 3)
        .build();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let s = cast_mode(
        &s,
        P0,
        &INTO_THE_FIRE,
        vec![],
        Payment::from_pool(),
        Some(1),
    );
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![bears, cub]);
    // Rule 401.4: the order on the bottom is the player's choice.
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::OrderCards { .. },
            ..
        })
    ));
    let s = choose(&s, P0, vec![bears, cub]);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_none());
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
    assert_eq!(s.player(P0).hand.len(), 4, "bolt plus three drawn");
    assert_eq!(
        s.player(P0).library.len(),
        2,
        "two went to the bottom, three drawn"
    );
}

/// Karsus Depthguard: "Defender. As long as this creature's power is 5 or
/// greater, it can attack as though it didn't have defender."
#[test]
fn karsus_depthguard_attacks_only_with_five_power() {
    let attack_with = |s: &GameState| {
        let guard = s.find_on_battlefield(P0, &KARSUS_DEPTHGUARD).unwrap();
        apply(
            s,
            GameAction::declare_attackers(
                P0,
                vec![AttackDeclaration {
                    attacker: guard,
                    target: AttackTarget::Player(P1),
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    let s = Scenario::new()
        .battlefield(P0, &[KARSUS_DEPTHGUARD])
        .step(Step::DeclareAttackers)
        .build();
    assert!(attack_with(&s).is_err());
    let s = Scenario::new()
        .battlefield(P0, &[KARSUS_DEPTHGUARD])
        .counters(P0, &KARSUS_DEPTHGUARD, CounterKind::PlusOnePlusOne, 1)
        .step(Step::DeclareAttackers)
        .build();
    assert!(attack_with(&s).is_ok());
}

/// Khenra Spellspear: "Trample. Prowess. {3}{U/P}: Transform this creature."
/// Gitaxian Spellstalker: "Trample, ward {2}, prowess, prowess."
#[test]
fn khenra_spellspear_transforms_into_a_double_prowess_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[KHENRA_SPELLSPEAR_GITAXIAN_SPELLSTALKER])
        .card_in_hand(P0, shock())
        .mana(P0, ManaType::Colorless, 3)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let spear = s
        .find_on_battlefield(P0, &KHENRA_SPELLSPEAR_GITAXIAN_SPELLSTALKER)
        .unwrap();
    let i = ability_index(&s, spear, "Transform this creature");
    let s = resolve_top(&activate(&s, P0, spear, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(face_name(&s, spear), "Gitaxian Spellstalker");
    assert_eq!((s.power(spear), s.toughness(spear)), (Some(3), Some(3)));
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&resolve_top(&s)));
    assert_eq!(s.power(spear), Some(5), "each prowess triggers separately");
}

/// A `{0}` instant: "Put a +1/+1 counter on target creature."
const GROW: OracleId = OracleId::from_static("test-mom-grow");

fn grow() -> CardDefinition {
    CardDefinition::instant(GROW, "Test Grow", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::PutCounters {
            on: Objects::Target(0),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(1),
        },
    )
}

/// Invasion of Kaldheim: "When this Siege enters, exile all cards from your
/// hand, then draw that many cards. Until the end of your next turn, you may
/// play cards exiled this way."
#[test]
fn invasion_of_kaldheim_exiles_the_hand_draws_and_lets_you_play_the_exiled() {
    let s = Scenario::new()
        .hand(
            P0,
            &[
                INVASION_OF_KALDHEIM_PYRE_OF_THE_WORLD_TREE,
                LIGHTNING_BOLT,
                GRIZZLY_BEARS,
            ],
        )
        .library(P0, &[FOREST, MOUNTAIN, ISLAND])
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &INVASION_OF_KALDHEIM_PYRE_OF_THE_WORLD_TREE,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.exile.len(), 2);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    let s = cast_from(&s, P0, bolt, vec![Target::Player(P1)], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
}

/// Pyre of the World Tree: "Discard a land card: This enchantment deals 2
/// damage to any target. Whenever you discard a land card, exile the top
/// card of your library. You may play that card this turn."
#[test]
fn pyre_of_the_world_tree_discards_lands_for_damage_and_cards() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[INVASION_OF_KALDHEIM_PYRE_OF_THE_WORLD_TREE])
        .hand(P0, &[FOREST, GRIZZLY_BEARS])
        .library(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let pyre = s
        .find_on_battlefield(P0, &INVASION_OF_KALDHEIM_PYRE_OF_THE_WORLD_TREE)
        .unwrap();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, pyre, "Discard a land card");
    let discarding = |id| Payment {
        additional: vec![AdditionalCost::Discard(id)],
        ..Payment::from_pool()
    };
    assert!(
        activate(&s, P0, pyre, i, vec![Target::Player(P1)], discarding(bears)).is_err(),
        "only a land card"
    );
    let s = activate(
        &s,
        P0,
        pyre,
        i,
        vec![Target::Player(P1)],
        discarding(forest),
    )
    .unwrap();
    // The discard trigger goes above the ability.
    let s = resolve_top(&s);
    let cub = exiled(&s, &BEAR_CUB);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
    assert!(cast_from(&s, P0, cub, vec![], Payment::from_pool()).is_ok());
}

/// Invasion of Mercadia: "When this Siege enters, you may discard a card. If
/// you do, draw two cards."
#[test]
fn invasion_of_mercadia_may_discard_to_draw_two() {
    let build = || {
        Scenario::new()
            .hand(P0, &[INVASION_OF_MERCADIA_KYREN_FLAMEWRIGHT, GRIZZLY_BEARS])
            .library(P0, &[FOREST, MOUNTAIN, ISLAND])
            .mana(P0, ManaType::Red, 2)
            .build()
    };
    let s = build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &INVASION_OF_MERCADIA_KYREN_FLAMEWRIGHT,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P0).hand.len(), 2);

    let s = build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &INVASION_OF_MERCADIA_KYREN_FLAMEWRIGHT,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![]);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Kyren Flamewright: "{2}{R}, {T}, Discard a card: Create two 1/1 blue and
/// red Elemental creature tokens. Creatures you control get +1/+0 and gain
/// haste until end of turn."
#[test]
fn kyren_flamewright_makes_elementals_and_pumps_your_creatures() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[INVASION_OF_MERCADIA_KYREN_FLAMEWRIGHT])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[FOREST])
        .mana(P0, ManaType::Red, 3)
        .build();
    let kyren = s
        .find_on_battlefield(P0, &INVASION_OF_MERCADIA_KYREN_FLAMEWRIGHT)
        .unwrap();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let i = ability_index(&s, kyren, "Create two");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            kyren,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Discard(forest)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let elementals = s.find_all_on_battlefield(P0, &token_oracle(&s, "Elemental Token"));
    assert_eq!(elementals.len(), 2);
    for e in elementals {
        assert_eq!(s.power(e), Some(2));
        assert!(s.has_keyword(e, Keyword::Haste));
    }
    assert_eq!(s.power(bears), Some(3));
    assert_eq!(s.power(kyren), Some(4));
    assert_eq!(s.power(cub), Some(2), "only your creatures");
}

/// The oracle id of the first token with this name on the battlefield.
fn token_oracle(s: &GameState, name: &str) -> OracleId {
    let id = s
        .find_on_battlefield_named(P0, name)
        .unwrap_or_else(|| panic!("no {name}"));
    s.object(id).unwrap().card.oracle_id.clone().unwrap()
}

/// Invasion of Tarkir: "When this Siege enters, reveal any number of Dragon
/// cards from your hand. When you do, this Siege deals X plus 2 damage to any
/// other target, where X is the number of cards revealed this way. (X can be
/// 0.)"
#[test]
fn invasion_of_tarkir_deals_two_plus_the_dragons_revealed() {
    let s = Scenario::new()
        .hand(
            P0,
            &[
                INVASION_OF_TARKIR_DEFIANT_THUNDERMAW,
                SHIVAN_DRAGON,
                GRIZZLY_BEARS,
            ],
        )
        .mana(P0, ManaType::Red, 2)
        .build();
    let dragon = s.find_in_hand(P0, &SHIVAN_DRAGON).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &INVASION_OF_TARKIR_DEFIANT_THUNDERMAW,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![dragon]);
    // Rule 701.20a: revealed, so the opponent sees the Dragon too.
    assert!(
        s.log
            .iter()
            .map(|l| l.render())
            .any(|l| l == "Shivan Dragon is revealed"),
        "{:?}",
        s.log
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 17);

    // X can be 0.
    let s = Scenario::new()
        .hand(P0, &[INVASION_OF_TARKIR_DEFIANT_THUNDERMAW, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &INVASION_OF_TARKIR_DEFIANT_THUNDERMAW,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = match s.pending {
        Some(Decision::EffectChoice { .. }) => choose(&s, P0, vec![]),
        _ => s,
    };
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 18);
}

/// Defiant Thundermaw: "Whenever a Dragon you control attacks, it deals 2
/// damage to any target."
#[test]
fn defiant_thundermaw_pings_when_a_dragon_attacks() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[INVASION_OF_TARKIR_DEFIANT_THUNDERMAW])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .step(Step::DeclareAttackers)
        .build();
    let maw = s
        .find_on_battlefield(P0, &INVASION_OF_TARKIR_DEFIANT_THUNDERMAW)
        .unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(maw, Keyword::Flying));
    assert!(s.has_keyword(maw, Keyword::Trample));
    let s2 = attack(&s, P0, &[bears], P1);
    assert!(
        s2.stack.is_empty() && s2.pending.is_none(),
        "a Bear isn't a Dragon"
    );
    let s = attack(&s, P0, &[maw], P1);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 18);
}

/// Lithomantic Barrage: "This spell can't be countered. Lithomantic Barrage
/// deals 1 damage to target creature or planeswalker. It deals 5 damage
/// instead if that target is white and/or blue."
#[test]
fn lithomantic_barrage_deals_five_to_white_or_blue_targets() {
    let barrage = |target: OracleId| {
        let s = Scenario::new()
            .hand(P0, &[LITHOMANTIC_BARRAGE])
            .battlefield(P1, std::slice::from_ref(&target))
            .mana(P0, ManaType::Red, 1)
            .build();
        let t = s.find_on_battlefield(P1, &target).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &LITHOMANTIC_BARRAGE,
            vec![Target::Object(t)],
            Payment::from_pool(),
        ));
        s.find_on_battlefield(P1, &target)
            .map(|id| s.object(id).unwrap().damage)
    };
    assert_eq!(barrage(SERRA_ANGEL), None, "white: 5 damage kills the 4/4");
    assert_eq!(barrage(WALL_OF_AIR), None, "blue: 5 damage kills the 1/5");
    assert_eq!(barrage(GRIZZLY_BEARS), Some(1), "green: 1 damage");
}

#[test]
fn lithomantic_barrage_cant_be_countered() {
    let s = Scenario::new()
        .hand(P0, &[LITHOMANTIC_BARRAGE])
        .hand(P1, &[COUNTERSPELL])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Red, 1)
        .mana(P1, ManaType::Blue, 2)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = cast(
        &s,
        P0,
        &LITHOMANTIC_BARRAGE,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P0));
    let barrage = spell_at(&s, 0);
    let s = cast(
        &s,
        P1,
        &COUNTERSPELL,
        vec![Target::Object(barrage)],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
}

/// Marauding Dreadship: "Haste. When this Vehicle enters, incubate 2. Crew 2."
#[test]
fn marauding_dreadship_incubates_and_crews() {
    let s = Scenario::new()
        .hand(P0, &[MARAUDING_DREADSHIP])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MARAUDING_DREADSHIP,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let incubator = s.find_on_battlefield_named(P0, "Incubator Token").unwrap();
    assert_eq!(plus_counters(&s, incubator), 2);
    let ship = s.find_on_battlefield(P0, &MARAUDING_DREADSHIP).unwrap();
    assert!(!s.characteristics(ship).unwrap().is_creature());
    let i = ability_index(&s, ship, "Crew");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            ship,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Tap(vec![bears])],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert!(s.characteristics(ship).unwrap().is_creature());
    assert!(s.has_keyword(ship, Keyword::Haste));
    assert_eq!(s.characteristics(ship).unwrap().power, Some(4));
}

/// Mirran Banesplitter: "Flash. When this Equipment enters, attach it to
/// target creature you control. Equipped creature gets +2/+0."
#[test]
fn mirran_banesplitter_flashes_in_and_attaches() {
    let s = Scenario::new()
        .hand(P0, &[MIRRAN_BANESPLITTER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .step(Step::End)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MIRRAN_BANESPLITTER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(s.power(bears), Some(4));
}

/// Nahiri's Warcrafting: "deals 5 damage to target creature, planeswalker, or
/// battle. Look at the top X cards of your library, where X is the excess
/// damage dealt this way. You may exile one of those cards. Put the rest on
/// the bottom of your library in a random order. You may play the exiled card
/// this turn."
#[test]
fn nahiris_warcrafting_exiles_one_of_the_excess_cards_to_play() {
    let s = Scenario::new()
        .hand(P0, &[NAHIRIS_WARCRAFTING])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P0, &[ISLAND, BEAR_CUB, MOUNTAIN, FOREST])
        .mana(P0, ManaType::Red, 3)
        .mana(P0, ManaType::Green, 2)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &NAHIRIS_WARCRAFTING,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    // 5 damage to a 2/2: 3 excess, so the top three are looked at.
    let cub = s
        .player(P0)
        .library
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(&BEAR_CUB))
        .unwrap();
    let s = choose(&s, P0, vec![cub]);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.player(P0).library.len(), 3);
    let cub = exiled(&s, &BEAR_CUB);
    assert!(cast_from(&s, P0, cub, vec![], Payment::from_pool()).is_ok());
}

/// Onakke Javelineer: "{T}: This creature deals 2 damage to target player or
/// battle." A creature isn't a legal target.
#[test]
fn onakke_javelineer_pings_players_and_battles() {
    let s = Scenario::new()
        .battlefield(P0, &[ONAKKE_JAVELINEER])
        .battlefield(
            P1,
            &[INVASION_OF_DOMINARIA_SERRA_FAITHKEEPER, GRIZZLY_BEARS],
        )
        .build();
    let jav = s.find_on_battlefield(P0, &ONAKKE_JAVELINEER).unwrap();
    let battle = s
        .find_on_battlefield(P1, &INVASION_OF_DOMINARIA_SERRA_FAITHKEEPER)
        .unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, jav, "2 damage");
    assert!(
        activate(
            &s,
            P0,
            jav,
            i,
            vec![Target::Object(bears)],
            Payment::default()
        )
        .is_err()
    );
    let before = defense(&s, battle);
    let s2 = resolve_top(
        &activate(
            &s,
            P0,
            jav,
            i,
            vec![Target::Object(battle)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(defense(&s2, battle), before - 2);
    let s = resolve_top(
        &activate(&s, P0, jav, i, vec![Target::Player(P1)], Payment::default()).unwrap(),
    );
    assert_eq!(s.player(P1).life, 18);
}

/// Pyretic Prankster: "{3}{B/P}: Transform this creature." Glistening
/// Goremonger: "When this creature dies, each opponent sacrifices an
/// artifact or creature of their choice."
#[test]
fn pyretic_prankster_transforms_into_a_goremonger_that_edicts_on_death() {
    let s = Scenario::new()
        .battlefield(P0, &[PYRETIC_PRANKSTER_GLISTENING_GOREMONGER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .card_in_hand(P0, shock())
        .mana(P0, ManaType::Colorless, 3)
        .mana(P0, ManaType::Black, 1)
        .build();
    let p = s
        .find_on_battlefield(P0, &PYRETIC_PRANKSTER_GLISTENING_GOREMONGER)
        .unwrap();
    let i = ability_index(&s, p, "Transform this creature");
    let s = resolve_top(&activate(&s, P0, p, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(face_name(&s, p), "Glistening Goremonger");
    assert_eq!((s.power(p), s.toughness(p)), (Some(3), Some(2)));
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(p)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

/// Ral's Reinforcements: "Create two 1/1 blue and red Elemental creature
/// tokens."
#[test]
fn rals_reinforcements_creates_two_elementals() {
    let s = Scenario::new()
        .hand(P0, &[RALS_REINFORCEMENTS])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RALS_REINFORCEMENTS,
        vec![],
        Payment::from_pool(),
    ));
    let elementals: Vec<ObjectId> = s
        .creatures_controlled_by(P0)
        .into_iter()
        .filter(|id| s.object(*id).unwrap().card.name == "Elemental Token")
        .collect();
    assert_eq!(elementals.len(), 2);
    for e in elementals {
        assert_eq!((s.power(e), s.toughness(e)), (Some(1), Some(1)));
        let c = s.characteristics(e).unwrap();
        assert!(c.colors.contains(&Color::Blue) && c.colors.contains(&Color::Red));
    }
}

/// Ramosian Greatsword: "Convoke. Equipped creature gets +3/+1 and has
/// trample. Equip {2}"
#[test]
fn ramosian_greatsword_equips_for_plus_three_and_trample() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, RAMOSIAN_GREATSWORD])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let sword = s.find_on_battlefield(P0, &RAMOSIAN_GREATSWORD).unwrap();
    let i = ability_index(&s, sword, "Equip");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            sword,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(5), Some(3)));
    assert!(s.has_keyword(bears, Keyword::Trample));
}

/// Redcap Heelslasher: "Backup 1. First strike."
#[test]
fn redcap_heelslasher_backs_up_with_first_strike() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[REDCAP_HEELSLASHER])
        .mana(P0, ManaType::Red, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &REDCAP_HEELSLASHER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(plus_counters(&s, bears), 1);
    assert!(s.has_keyword(bears, Keyword::FirstStrike));
}

/// Scrappy Bruiser: "Whenever this creature attacks, up to one target
/// attacking creature gets +2/+0 and gains trample until end of turn. Return
/// that creature to its owner's hand at end of combat."
#[test]
fn scrappy_bruiser_pumps_an_attacker_and_returns_it() {
    let s = Scenario::new()
        .battlefield(P0, &[SCRAPPY_BRUISER, GRIZZLY_BEARS])
        .step(Step::DeclareAttackers)
        .build();
    let bruiser = s.find_on_battlefield(P0, &SCRAPPY_BRUISER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[bruiser, bears], P1);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(s.power(bears), Some(4));
    assert!(s.has_keyword(bears, Keyword::Trample));
    let s = advance_until(&s, |s| {
        s.turn.step == Step::EndOfCombat && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &SCRAPPY_BRUISER).is_some());
}

/// Searing Barb: "deals 2 damage to any target. If it's a creature, it can't
/// block this turn. Incubate 1."
#[test]
fn searing_barb_stops_a_creature_blocking_and_incubates() {
    let s = Scenario::new()
        .hand(P0, &[SEARING_BARB])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[WALL_OF_AIR])
        .mana(P0, ManaType::Red, 3)
        .build();
    let wall = s.find_on_battlefield(P1, &WALL_OF_AIR).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SEARING_BARB,
        vec![Target::Object(wall)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(wall).unwrap().damage, 2);
    let incubator = s.find_on_battlefield_named(P0, "Incubator Token").unwrap();
    assert_eq!(plus_counters(&s, incubator), 1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let r = apply(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: wall,
                attacker: bears,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(r.is_err());
}

#[test]
fn searing_barb_to_a_player_just_incubates() {
    let s = Scenario::new()
        .hand(P0, &[SEARING_BARB])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SEARING_BARB,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 18);
    assert!(s.find_on_battlefield_named(P0, "Incubator Token").is_some());
}

/// Shatter the Source: "Convoke. Choose one — • deals 6 damage to target
/// creature, planeswalker, or battle. • Destroy target artifact."
#[test]
fn shatter_the_source_deals_six_or_destroys_an_artifact() {
    let s = Scenario::new()
        .hand(P0, &[SHATTER_THE_SOURCE])
        .battlefield(P1, &[SERRA_ANGEL, ORNITHOPTER])
        .mana(P0, ManaType::Red, 6)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let thopter = s.find_on_battlefield(P1, &ORNITHOPTER).unwrap();
    let s1 = resolve_top(&cast_mode(
        &s,
        P0,
        &SHATTER_THE_SOURCE,
        vec![Target::Object(angel)],
        Payment::from_pool(),
        Some(0),
    ));
    assert!(s1.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    let s2 = resolve_top(&cast_mode(
        &s,
        P0,
        &SHATTER_THE_SOURCE,
        vec![Target::Object(thopter)],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(s2.find_on_battlefield(P1, &ORNITHOPTER).is_none());
    assert!(s2.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
}

/// Shivan Branch-Burner: "Convoke. Flying, haste." Seven mana's worth, paid
/// by tapping creatures.
#[test]
fn shivan_branch_burner_is_cast_with_convoke() {
    let s = Scenario::new()
        .hand(P0, &[SHIVAN_BRANCH_BURNER])
        .battlefield(
            P0,
            &[
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
            ],
        )
        .mana(P0, ManaType::Red, 2)
        .build();
    let bears = s.find_all_on_battlefield(P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHIVAN_BRANCH_BURNER,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Convoke(bears)],
            ..Payment::from_pool()
        },
    ));
    let dragon = s.find_on_battlefield(P0, &SHIVAN_BRANCH_BURNER).unwrap();
    assert!(s.has_keyword(dragon, Keyword::Flying));
    assert!(s.has_keyword(dragon, Keyword::Haste));
}

/// Trailblazing Historian: "Haste. {T}: Another target creature gains haste
/// until end of turn."
#[test]
fn trailblazing_historian_gives_another_creature_haste() {
    let s = Scenario::new()
        .battlefield(P0, &[TRAILBLAZING_HISTORIAN, GRIZZLY_BEARS])
        .build();
    let hist = s.find_on_battlefield(P0, &TRAILBLAZING_HISTORIAN).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, hist, "gains haste");
    assert!(
        activate(
            &s,
            P0,
            hist,
            i,
            vec![Target::Object(hist)],
            Payment::default()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            hist,
            i,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.has_keyword(bears, Keyword::Haste));
}

/// Volcanic Spite: "deals 3 damage to target creature, planeswalker, or
/// battle. You may put a card from your hand on the bottom of your library.
/// If you do, draw a card."
#[test]
fn volcanic_spite_may_cycle_a_card_from_hand() {
    let build = || {
        Scenario::new()
            .hand(P0, &[VOLCANIC_SPITE, GRIZZLY_BEARS])
            .battlefield(P1, &[SERRA_ANGEL])
            .library(P0, &[FOREST, MOUNTAIN])
            .mana(P0, ManaType::Red, 2)
            .build()
    };
    let s = build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &VOLCANIC_SPITE,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(angel).unwrap().damage, 3);
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(s.player(P0).library.len(), 2);

    let s = build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &VOLCANIC_SPITE,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![]);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P0).library.len(), 2);
}

/// Voldaren Thrillseeker: "Backup 2. {1}, Sacrifice this creature: It deals
/// damage equal to its power to any target."
#[test]
fn voldaren_thrillseeker_grants_its_sacrifice_ability() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[VOLDAREN_THRILLSEEKER])
        .mana(P0, ManaType::Red, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &VOLDAREN_THRILLSEEKER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(plus_counters(&s, bears), 2);
    let i = ability_index(&s, bears, "Sacrifice this creature");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            bears,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 16, "the Bears' power, 4");
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
}

/// War-Trained Slasher: "Menace. Whenever this creature attacks a battle,
/// double its power until end of turn."
#[test]
fn war_trained_slasher_doubles_its_power_attacking_a_battle() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[WAR_TRAINED_SLASHER, INVASION_OF_DOMINARIA_SERRA_FAITHKEEPER],
        )
        .step(Step::DeclareAttackers)
        .build();
    let slasher = s.find_on_battlefield(P0, &WAR_TRAINED_SLASHER).unwrap();
    let battle = s
        .find_on_battlefield(P0, &INVASION_OF_DOMINARIA_SERRA_FAITHKEEPER)
        .unwrap();
    let s2 = attack(&s, P0, &[slasher], P1);
    assert!(s2.stack.is_empty());
    assert_eq!(s2.power(slasher), Some(4));
    let s = attack_battle(&s, slasher, battle);
    let s = resolve_top(&s);
    assert_eq!(s.power(slasher), Some(8));
}

/// Wrenn's Resolve: "Exile the top two cards of your library. Until the end
/// of your next turn, you may play those cards."
#[test]
fn wrenns_resolve_exiles_two_cards_to_play() {
    let s = Scenario::new()
        .hand(P0, &[WRENNS_RESOLVE])
        .library(P0, &[BEAR_CUB, LIGHTNING_BOLT, FOREST])
        .mana(P0, ManaType::Red, 4)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &WRENNS_RESOLVE, vec![], Payment::from_pool()));
    assert_eq!(s.exile.len(), 2);
    let cub = exiled(&s, &BEAR_CUB);
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    assert!(cast_from(&s, P0, cub, vec![], Payment::from_pool()).is_ok());
    let r = cast_from(&s, P0, bolt, vec![Target::Player(P1)], Payment::from_pool());
    assert!(r.is_ok(), "{:?}", r.err());
    assert_eq!(s.player(P0).library.len(), 1);
}

/// Axgard Artisan: "Whenever one or more +1/+1 counters are put on this
/// creature for the first time each turn, create a Treasure token."
#[test]
fn axgard_artisan_makes_one_treasure_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[AXGARD_ARTISAN])
        .card_in_hand(P0, grow())
        .card_in_hand(P0, grow())
        .build();
    let artisan = s.find_on_battlefield(P0, &AXGARD_ARTISAN).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GROW,
        vec![Target::Object(artisan)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(
        s.find_all_on_battlefield(P0, &token_oracle(&s, "Treasure Token"))
            .len(),
        1
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &GROW,
        vec![Target::Object(artisan)],
        Payment::from_pool(),
    ));
    assert!(
        s.stack.is_empty(),
        "the second time this turn doesn't trigger"
    );
    assert_eq!(plus_counters(&s, artisan), 2);
    assert_eq!(
        s.find_all_on_battlefield(P0, &token_oracle(&s, "Treasure Token"))
            .len(),
        1
    );
}

/// Cragsmasher Yeti: "Mountaincycling {2}. Backup 2. Trample." The cycling
/// ability is printed before backup, so it isn't granted.
#[test]
fn cragsmasher_yeti_backs_up_with_trample_but_not_cycling() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[CRAGSMASHER_YETI])
        .mana(P0, ManaType::Red, 6)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CRAGSMASHER_YETI,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(plus_counters(&s, bears), 2);
    assert!(s.has_keyword(bears, Keyword::Trample));
    assert!(
        !s.abilities_of(bears)
            .iter()
            .any(|a| matches!(a, Ability::Cycling { .. })),
        "typecycling is printed above backup"
    );
}

#[test]
fn cragsmasher_yeti_mountaincycles() {
    let s = Scenario::new()
        .hand(P0, &[CRAGSMASHER_YETI])
        .library(P0, &[FOREST, MOUNTAIN])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let yeti = s.find_in_hand(P0, &CRAGSMASHER_YETI).unwrap();
    let i = ability_index(&s, yeti, "cycling");
    let s = resolve_top(&activate(&s, P0, yeti, i, vec![], Payment::from_pool()).unwrap());
    let mountain = find_in_library(&s, P0, &MOUNTAIN).unwrap();
    let s = choose(&s, P0, vec![mountain]);
    assert!(s.find_in_hand(P0, &MOUNTAIN).is_some());
}

/// Orthion, Hero of Lavabrink: "{1}{R}, {T}: Create a token that's a copy of
/// another target creature you control. It gains haste. Sacrifice it at the
/// beginning of the next end step. Activate only as a sorcery." And the
/// five-copies ability for {6}{R}{R}{R}.
#[test]
fn orthion_copies_another_creature_for_a_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[ORTHION_HERO_OF_LAVABRINK, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 2)
        .build();
    let orthion = s
        .find_on_battlefield(P0, &ORTHION_HERO_OF_LAVABRINK)
        .unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, orthion, "Create a token");
    assert!(
        activate(
            &s,
            P0,
            orthion,
            i,
            vec![Target::Object(orthion)],
            Payment::from_pool()
        )
        .is_err(),
        "another creature"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            orthion,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let copies = s.find_all_on_battlefield(P0, &GRIZZLY_BEARS);
    assert_eq!(copies.len(), 2);
    let token = copies.into_iter().find(|id| *id != bears).unwrap();
    assert!(s.has_keyword(token, Keyword::Haste));
    let s = through_end_step(&s);
    assert_eq!(s.find_all_on_battlefield(P0, &GRIZZLY_BEARS), vec![bears]);
}

/// Orthion: "It gains haste" states no duration (rule 611.2a): if the
/// sacrifice is countered, the token keeps haste after the turn.
#[test]
fn orthions_token_keeps_haste_past_the_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[ORTHION_HERO_OF_LAVABRINK, GRIZZLY_BEARS, ISLAND])
        .hand(P0, &[STIFLE])
        .mana(P0, ManaType::Red, 2)
        .build();
    let orthion = s
        .find_on_battlefield(P0, &ORTHION_HERO_OF_LAVABRINK)
        .unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let i = ability_index(&s, orthion, "Create a token");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            orthion,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let token = s
        .find_all_on_battlefield(P0, &GRIZZLY_BEARS)
        .into_iter()
        .find(|id| *id != bears)
        .unwrap();
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let sacrifice = s.stack[0].ability_id.unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &STIFLE,
        vec![Target::Object(sacrifice)],
        Payment::tap(&[island]),
    ));
    let s = advance_until(&s, |s| s.turn.active_player == P1 && s.priority.is_some());
    assert!(s.has_keyword(token, Keyword::Haste));
}

#[test]
fn orthion_makes_five_copies_with_the_big_ability() {
    let s = Scenario::new()
        .battlefield(P0, &[ORTHION_HERO_OF_LAVABRINK, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 9)
        .build();
    let orthion = s
        .find_on_battlefield(P0, &ORTHION_HERO_OF_LAVABRINK)
        .unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, orthion, "five tokens");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            orthion,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.find_all_on_battlefield(P0, &GRIZZLY_BEARS).len(), 6);
    let s = through_end_step(&s);
    assert_eq!(s.find_all_on_battlefield(P0, &GRIZZLY_BEARS), vec![bears]);
}
