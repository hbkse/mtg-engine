//! Combat trigger conditions and creatures entering combat: "attacks alone"
//! (506.5), "attacks and isn't blocked" (508.3f / 509.3g), "blocks" and
//! "becomes blocked" (509.3a-d), "at end of combat" (511.2), "defending
//! player" (508.5), and creatures put onto the battlefield attacking (508.4)
//! or blocking (509.4).

use crate::cards::ids::*;

use crate::common::*;

use mtg_engine::*;

fn attacking(s: &GameState, attackers: &[ObjectId]) -> GameState {
    let s = attack(s, P0, attackers, P1);
    to_blockers(&s)
}

/// Passes until the defending player is asked for blockers.
fn to_blockers(s: &GameState) -> GameState {
    advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    })
}

fn at_step(s: &GameState, step: Step) -> GameState {
    advance_until(s, |s| s.turn.step == step && s.pending.is_none())
}

#[test]
fn wall_of_junk_returns_to_hand_at_end_of_combat_after_blocking() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[WALL_OF_JUNK])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let wall = s.find_on_battlefield(P1, &WALL_OF_JUNK).unwrap();
    let s = block(&attacking(&s, &[bear]), P1, wall, bear);
    // Rule 509.3a: "when this creature blocks" triggers as it's declared.
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(s.delayed_triggers.len() == 1, "return it at end of combat");
    // Rule 511.2: the delayed ability triggers as the end of combat step begins.
    let s = at_step(&s, Step::EndOfCombat);
    assert_eq!(s.stack.len(), 1);
    assert!(s.find_on_battlefield(P1, &WALL_OF_JUNK).is_some());
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P1, &WALL_OF_JUNK).is_some());
}

#[test]
fn engulfing_slagwurm_triggers_once_for_each_creature_blocking_it() {
    // Rule 509.3d: "becomes blocked by a creature" triggers per blocker.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ENGULFING_SLAGWURM])
        .battlefield(P1, &[BEAR_CUB, BEAR_CUB])
        .build();
    let wurm = s.find_on_battlefield(P0, &ENGULFING_SLAGWURM).unwrap();
    let bears = s.find_all_on_battlefield(P1, &BEAR_CUB);
    let s = attacking(&s, &[wurm]);
    let s = apply(
        &s,
        GameAction::declare_blockers(
            P1,
            bears
                .iter()
                .map(|b| BlockDeclaration {
                    blocker: *b,
                    attacker: wurm,
                })
                .collect(),
        )
        .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&resolve_top(&s));
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert_eq!(s.player(P0).life, 24, "2 life for each Bear's toughness");
}

#[test]
fn engulfing_slagwurm_blocking_destroys_the_attacker() {
    // Rule 509.3b: "blocks a creature": that creature is the attacker.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[ENGULFING_SLAGWURM])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let wurm = s.find_on_battlefield(P1, &ENGULFING_SLAGWURM).unwrap();
    let s = block(&attacking(&s, &[bear]), P1, wurm, bear);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert_eq!(s.player(P1).life, 22);
}

/// Rules 509.3b / 509.3f: "whenever this creature blocks a creature with
/// flying" triggers once for each attacker it blocks that has flying as
/// it's blocked, and not for one without.
#[test]
fn blocks_a_creature_with_a_quality_checks_the_attacker() {
    let netter = CardDefinition::creature(
        OracleId::new("test-netter"),
        "Test Netter",
        "{0}",
        &[],
        1,
        4,
    )
    .with_keywords(&[Keyword::Reach])
    .with_ability(Ability::triggered(
        Trigger::Blocks {
            what: ObjectFilter::attached_self(),
            each_creature: true,
            blocked: Some(ObjectFilter::creature().with_keyword(Keyword::Flying)),
        },
        vec![],
        Effect::gain_life(1),
    ));
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB, SERRA_ANGEL])
        .permanent(P1, netter)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let netter = s.find_on_battlefield_named(P1, "Test Netter").unwrap();
    let blocked_bear = block(&attacking(&s, &[bear, angel]), P1, netter, bear);
    assert!(blocked_bear.stack.is_empty(), "the Bear has no flying");
    let blocked_angel = block(&attacking(&s, &[bear, angel]), P1, netter, angel);
    assert_eq!(blocked_angel.stack.len(), 1);
    let life = blocked_angel.player(P1).life;
    assert_eq!(resolve_top(&blocked_angel).player(P1).life, life + 1);
}

/// Rule 509.3b: the trigger is about both creatures of the block, so "whenever
/// a creature blocks a creature, [the blocker] ..." finds the one that
/// blocked, whichever that was.
#[test]
fn blocks_a_creature_knows_the_blocker_too() {
    let watcher = CardDefinition::enchantment(OracleId::new("test-watcher"), "Test Watcher", "{0}")
        .with_ability(Ability::triggered(
            Trigger::Blocks {
                what: ObjectFilter::creature(),
                each_creature: true,
                blocked: None,
            },
            vec![],
            Effect::Sequence(vec![
                Effect::pump(Objects::Triggering, -1, 0),
                Effect::pump(Objects::TriggeringOther, 3, 0),
            ]),
        ));
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SERRA_ANGEL, HILL_GIANT])
        .battlefield(P1, &[BEAR_CUB, GRIZZLY_BEARS])
        .permanent(P1, watcher)
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let power = |s: &GameState, id| s.characteristics(id).unwrap().power.unwrap();
    // Two blockers for the same attacker: each trigger has its own.
    let s = try_declare_blocks(
        &attacking(&s, &[giant]),
        P1,
        &[(cub, giant), (bears, giant)],
    )
    .unwrap();
    assert_eq!(s.stack.len(), 2);
    let one = resolve_top(&s);
    assert_eq!(power(&one, cub) + power(&one, bears), 7);
    let s = resolve_stack(&one);
    assert_eq!(
        (power(&s, cub), power(&s, bears), power(&s, giant)),
        (5, 5, 1)
    );
}

#[test]
fn swamp_mosquito_poisons_the_defending_player_only_if_unblocked() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SWAMP_MOSQUITO])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let mosquito = s.find_on_battlefield(P0, &SWAMP_MOSQUITO).unwrap();
    // Rules 508.3f / 509.3g: it triggers once blockers are declared.
    let s = attacking(&s, &[mosquito]);
    assert!(s.stack.is_empty(), "not when it attacks");
    let s = apply(
        &s,
        GameAction::declare_blockers(P1, vec![]).build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert_eq!(s.stack.len(), 1);
    // Rule 508.5: "defending player" is the player it's attacking.
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).poison(), 1);
    assert_eq!(s.player(P0).poison(), 0);
}

/// Rule 508.5: "defending player" in an Aura's "whenever enchanted
/// creature attacks" ability is the player that creature is attacking.
#[test]
fn defending_player_in_an_auras_attack_trigger() {
    let aura = CardDefinition::aura(
        OracleId::new("test-drain-aura"),
        "Drain Aura",
        "{B}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::attached()),
            vec![],
            Effect::LoseLife {
                player: PlayerRef::DefendingPlayer,
                amount: Amount::Fixed(2),
            },
        )
        .with_text("Whenever enchanted creature attacks, defending player loses 2 life."),
    );
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .card_in_hand(P0, aura)
        .mana(P0, ManaType::Black, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let card = s.find_in_hand_named(P0, "Drain Aura").unwrap();
    let s = cast_from(
        &s,
        P0,
        card,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bear], P1);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 20);
}

#[test]
fn sigil_of_valor_only_when_attacking_alone() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB, BEAR_CUB, BEAR_CUB])
        .attached(P0, &SIGIL_OF_VALOR, P0, &BEAR_CUB)
        .build();
    let bears = s.find_all_on_battlefield(P0, &BEAR_CUB);
    // Rule 506.5: the only creature declared as an attacker.
    let alone = attack(&s, P0, &bears[..1], P1);
    assert_eq!(alone.stack.len(), 1);
    let alone = resolve_top(&alone);
    assert_eq!(
        alone.power(bears[0]),
        Some(4),
        "+1/+1 for each of two others"
    );
    let together = attack(&s, P0, &bears[..2], P1);
    assert!(together.stack.is_empty());
}

#[test]
fn kari_zev_makes_ragavan_attacking_and_exiles_it_at_end_of_combat() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[KARI_ZEV_SKYSHIP_RAIDER])
        .build();
    let kari = s.find_on_battlefield(P0, &KARI_ZEV_SKYSHIP_RAIDER).unwrap();
    let s = resolve_top(&attack(&s, P0, &[kari], P1));
    let ragavan = s.find_on_battlefield_named(P0, "Ragavan").unwrap();
    let obj = s.object(ragavan).unwrap();
    // Rule 508.4: attacking the only thing it could, tapped as it entered.
    assert_eq!(obj.attacking, Some(AttackTarget::Player(P1)));
    assert!(obj.tapped);
    assert!(s.stack.is_empty(), "it never attacked, so nothing triggers");
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 20 - 1 - 2);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield_named(P0, "Ragavan").is_none());
}

#[test]
fn brimaz_token_enters_attacking_and_can_go_unblocked() {
    // Rule 508.4: Brimaz's token is attacking the defending player; it
    // wasn't declared, so it isn't tapped by attacking (508.1f).
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BRIMAZ_KING_OF_ORESKOS])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let brimaz = s.find_on_battlefield(P0, &BRIMAZ_KING_OF_ORESKOS).unwrap();
    let s = resolve_top(&attack(&s, P0, &[brimaz], P1));
    let cat = s
        .find_on_battlefield_named(P0, "Cat Soldier Token")
        .unwrap();
    assert_eq!(
        s.object(cat).unwrap().attacking,
        Some(AttackTarget::Player(P1))
    );
    assert!(
        !s.object(cat).unwrap().tapped,
        "put onto the battlefield untapped"
    );
    let s = to_blockers(&s);
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = block(&s, P1, bear, brimaz);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 19, "the Cat Soldier dealt 1");
}

#[test]
fn a_creature_put_onto_the_battlefield_blocking_is_a_blocker() {
    // Rule 509.4: Brimaz blocks the Slagwurm, its token enters blocking the
    // Slagwurm too. The Slagwurm "becomes blocked by a creature" for both
    // (509.3d), but "blocks" triggers only for the declared blocker.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ENGULFING_SLAGWURM])
        .battlefield(P1, &[BRIMAZ_KING_OF_ORESKOS])
        .build();
    let wurm = s.find_on_battlefield(P0, &ENGULFING_SLAGWURM).unwrap();
    let brimaz = s.find_on_battlefield(P1, &BRIMAZ_KING_OF_ORESKOS).unwrap();
    let s = block(&attacking(&s, &[wurm]), P1, brimaz, wurm);
    // Active player's trigger first on the stack (APNAP), so Brimaz's
    // (nonactive player's) resolves first.
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    let cat = s
        .find_on_battlefield_named(P1, "Cat Soldier Token")
        .unwrap();
    assert_eq!(s.object(cat).unwrap().blocking, vec![wurm]);
    assert_eq!(s.stack.len(), 2, "the Slagwurm triggered for the token");
    let s = resolve_top(&resolve_top(&s));
    assert!(s.find_on_battlefield(P1, &BRIMAZ_KING_OF_ORESKOS).is_none());
    assert!(
        s.find_on_battlefield_named(P1, "Cat Soldier Token")
            .is_none()
    );
    assert_eq!(s.player(P0).life, 25);
}

#[test]
fn the_controller_chooses_what_a_creature_put_into_combat_attacks() {
    // Rule 508.4: with a planeswalker to attack too, Kari Zev's controller
    // chooses what Ragavan attacks.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[KARI_ZEV_SKYSHIP_RAIDER])
        .battlefield(P1, &[AJANI_CALLER_OF_THE_PRIDE])
        .build();
    let kari = s.find_on_battlefield(P0, &KARI_ZEV_SKYSHIP_RAIDER).unwrap();
    let ajani = s
        .find_on_battlefield(P1, &AJANI_CALLER_OF_THE_PRIDE)
        .unwrap();
    let s = resolve_top(&attack(&s, P0, &[kari], P1));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::AttackTarget { options, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected an attack-target choice, got {:?}", s.pending);
    };
    let i = options
        .iter()
        .position(|o| *o == AttackTarget::Planeswalker(ajani))
        .unwrap();
    let s = option(&s, P0, i);
    let ragavan = s.find_on_battlefield_named(P0, "Ragavan").unwrap();
    assert_eq!(
        s.object(ragavan).unwrap().attacking,
        Some(AttackTarget::Planeswalker(ajani))
    );
}

#[test]
fn until_end_of_combat_ends_with_the_combat_phase() {
    // Rules 500.5a / 511.2: Murk Dwellers' +2/+0 lasts through the end of
    // combat step and ends as the combat phase ends.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[MURK_DWELLERS])
        .build();
    let dwellers = s.find_on_battlefield(P0, &MURK_DWELLERS).unwrap();
    let s = to_blockers(&attack(&s, P0, &[dwellers], P1));
    let s = apply(
        &s,
        GameAction::declare_blockers(P1, vec![]).build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.power(dwellers), Some(4));
    let s = at_step(&s, Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 16);
    assert_eq!(s.power(dwellers), Some(4), "still during combat");
    let s = at_step(&s, Step::PostcombatMain);
    assert_eq!(s.power(dwellers), Some(2));
}

/// Rules 506.1 / 700.1: "if this creature attacked or blocked this combat",
/// looked up among the events of the current combat phase only.
#[test]
fn at_end_of_combat_if_it_attacked_or_blocked_this_combat() {
    let this = || ObjectFilter::attached_self();
    let veteran = CardDefinition::creature(
        OracleId::new("test-veteran"),
        "Veteran",
        "{0}",
        &["Test"],
        1,
        5,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(Ability::triggered_if(
        Trigger::step_begins(Step::EndOfCombat, Who::Any),
        Condition::Any(vec![
            Condition::Happened {
                event: EventFilter::new(EventKind::Attacked).object(this()),
                window: Window::ThisCombat,
            },
            Condition::Happened {
                event: EventFilter::new(EventKind::Blocks).object(this()),
                window: Window::ThisCombat,
            },
        ]),
        vec![],
        Effect::GainLife {
            player: PlayerRef::Controller,
            amount: Amount::Fixed(1),
        },
    ));
    let s = Scenario::new()
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .permanent(P0, veteran)
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let veteran = s.find_on_battlefield_named(P0, "Veteran").unwrap();
    // It attacks: the ability triggers at end of combat.
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[veteran], P1);
    let s = at_step(&s, Step::EndOfCombat);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 21);
    // P1's turn: it blocks, so it triggers again.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = to_blockers(&attack(&s, P1, &[bear], P0));
    let s = act(
        &s,
        GameAction::declare_blockers(
            P0,
            vec![BlockDeclaration {
                blocker: veteran,
                attacker: bear,
            }],
        )
        .build(),
    );
    let s = at_step(&s, Step::EndOfCombat);
    assert_eq!(s.stack.len(), 1);
    // Next turn it neither attacks nor blocks: the earlier combats don't count.
    let s = resolve_top(&s);
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = act(&s, GameAction::declare_attackers(P0, vec![]).build());
    let s = at_step(&s, Step::EndOfCombat);
    assert!(s.stack.is_empty());
}

/// Rules 508.1 / 603.2: "whenever you attack with two or more creatures
/// with flying" counts only the attackers with flying.
#[test]
fn tide_skimmer_counts_only_attackers_with_flying() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .unknown_library(P0, 5)
        .battlefield(P0, &[TIDE_SKIMMER, BEAR_CUB])
        .build();
    let skimmer = s.find_on_battlefield(P0, &TIDE_SKIMMER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[skimmer, bear], P1);
    assert!(s.stack.is_empty(), "one creature with flying");
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .unknown_library(P0, 5)
        .battlefield(P0, &[TIDE_SKIMMER, TIDE_SKIMMER])
        .build();
    let skimmers = s.find_all_on_battlefield(P0, &TIDE_SKIMMER);
    let s = attack(&s, P0, &skimmers, P1);
    // Each Skimmer triggers once for the declaration.
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
}

#[test]
fn the_creatures_declared_in_that_attack() {
    // Rules 508.3d / 603.2c: Angelic Guardian's "they" are the creatures
    // declared as attackers, once for the declaration; one that stayed
    // home gains nothing.
    let s = Scenario::new()
        .battlefield(P0, &[ANGELIC_GUARDIAN, BEAR_CUB, LLANOWAR_ELVES])
        .build();
    let guardian = s.find_on_battlefield(P0, &ANGELIC_GUARDIAN).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[guardian, bear], P1);
    assert_eq!(s.stack.len(), 1, "one trigger");
    let s = resolve_top(&s);

    assert!(s.has_keyword(guardian, Keyword::Indestructible));
    assert!(s.has_keyword(bear, Keyword::Indestructible));
    assert!(!s.has_keyword(elves, Keyword::Indestructible));
}

/// Rules 510.2 / 603.2c: "whenever this creature deals combat damage"
/// triggers once for all the combat damage it deals at the same time, even
/// split among two blockers, and "that much" is the total.
#[test]
fn deals_combat_damage_triggers_once_when_split_among_blockers() {
    let brute =
        CardDefinition::creature(OracleId::new("test-brute"), "Test Brute", "{0}", &[], 4, 4)
            .with_ability(Ability::triggered(
                Trigger::deals_damage(
                    ObjectFilter::attached_self(),
                    Some(true),
                    DamageRecipient::Anything,
                ),
                vec![],
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::EventAmount,
                },
            ));
    let s = Scenario::new()
        .permanent(P0, brute)
        .battlefield(P1, &[GRIZZLY_BEARS, GRIZZLY_BEARS])
        .build();
    let brute = s.find_on_battlefield_named(P0, "Test Brute").unwrap();
    let bears: Vec<ObjectId> = s
        .battlefield
        .iter()
        .copied()
        .filter(|id| *id != brute)
        .collect();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attacking(&s, &[brute]);
    let blocks = bears
        .iter()
        .map(|b| BlockDeclaration {
            blocker: *b,
            attacker: brute,
        })
        .collect();
    let s = act(&s, GameAction::declare_blockers(P1, blocks).build());
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    assert!(bears.iter().all(|b| s.object(*b).is_none()), "2 each");
    assert_eq!(s.stack.len(), 1, "one trigger");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 24);
}

/// Rule 508.1b: "whenever an opponent attacks a planeswalker you control
/// with one or more creatures" (`EventPredicate::AttackedObject`): an
/// attack on the planeswalker triggers it, one on the player doesn't.
#[test]
fn an_attack_on_a_planeswalker_you_control_triggers() {
    let oath = CardDefinition::enchantment(OracleId::new("test-oath"), "Test Oath", "{0}")
        .with_ability(
            Ability::triggered(
                Trigger::On(
                    EventFilter::attacked(Who::Opponent).with(EventPredicate::AttackedObject(
                        ObjectFilter::permanent()
                            .with_type(CardType::Planeswalker)
                            .you_control(),
                    )),
                ),
                vec![],
                Effect::gain_life(2),
            )
            .with_text("gain"),
        );
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::BeginningOfCombat)
        .permanent(P0, oath)
        .permanent(P0, test_jace())
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let jace = s.find_on_battlefield_named(P0, "Test Jace").unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let declare = |target: AttackTarget| {
        act(
            &s,
            GameAction::declare_attackers(
                P1,
                vec![AttackDeclaration {
                    attacker: bears,
                    target,
                }],
            )
            .build(),
        )
    };
    let at_jace = declare(AttackTarget::Planeswalker(jace));
    assert_eq!(at_jace.stack.len(), 1, "it triggers");
    let at_player = declare(AttackTarget::Player(P0));
    assert!(at_player.stack.is_empty());
}

/// Rules 207.2c / 508.1 / 603.4: pack tactics, "whenever this creature
/// attacks, if you attacked with creatures with total power 6 or greater
/// this combat": the attackers' power as declared.
#[test]
fn pack_tactics_counts_the_power_attacked_with() {
    let tactician = CardDefinition::creature(
        OracleId::new("test-tactician"),
        "Test Tactician",
        "{0}",
        &["Goblin"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::this_attacks(),
            Condition::attacked_with_total_power(6),
            vec![],
            Effect::gain_life(1),
        )
        .with_text("pack tactics"),
    );
    let s = Scenario::new()
        .step(Step::BeginningOfCombat)
        .permanent(P0, tactician)
        .battlefield(P0, &[HILL_GIANT, GRIZZLY_BEARS])
        .build();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let me = s.find_on_battlefield_named(P0, "Test Tactician").unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    // 2 + 3 + 2 = 7: it triggers.
    let all = attack(&s, P0, &[me, giant, bears], P1);
    assert_eq!(all.stack.len(), 1);
    // 2 + 3 = 5: it doesn't.
    let two = attack(&s, P0, &[me, giant], P1);
    assert!(two.stack.is_empty());
}

/// Rules 506.2, 508.5: "defending player" in the ability of a creature that
/// isn't attacking ("whenever a creature you control attacks, defending
/// player loses 2 life") is the player being attacked.
#[test]
fn rule_506_2_defending_player_for_a_source_that_isnt_attacking() {
    let captain = CardDefinition::creature(
        OracleId::new("test-drain-captain"),
        "Drain Captain",
        "{B}",
        &["Human"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::creature().you_control()),
            vec![],
            Effect::LoseLife {
                player: PlayerRef::DefendingPlayer,
                amount: Amount::Fixed(2),
            },
        )
        .with_text("Whenever a creature you control attacks, defending player loses 2 life."),
    );
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .permanent(P0, captain)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bear], P1);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 20);
}

/// Rule 603.2c: "whenever one or more creatures attack" written as an
/// attack event with no object predicate triggers once for the
/// declaration, and "those creatures" are the attackers, the same as
/// with `.object(ObjectFilter::creature())`.
#[test]
fn rule_603_2c_one_or_more_attack_triggers_without_an_object_filter() {
    let watcher = |filter: EventFilter| {
        CardDefinition::enchantment(OracleId::new("test-watcher"), "Watcher", "{0}").with_ability(
            Ability::triggered(
                Trigger::OneOrMore(filter),
                vec![],
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Aggregate {
                        over: Objects::named("them"),
                        what: Aggregate::Count,
                    },
                },
            )
            .with_text("Whenever one or more creatures attack, you gain 1 life for each of them."),
        )
    };
    for filter in [
        EventFilter::new(EventKind::Attacked),
        EventFilter::new(EventKind::Attacked).object(ObjectFilter::creature()),
    ] {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
            .permanent(P0, watcher(filter.clone()))
            .build();
        let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
        let s = attack(&s, P0, &[bear, lions], P1);
        assert_eq!(s.stack.len(), 1, "once: {filter:?}");
        let s = resolve_top(&s);
        assert_eq!(s.player(P0).life, 22, "both attackers: {filter:?}");
    }
}

/// Rule 603.7c: "choose a color. Whenever this creature becomes blocked by a
/// creature of that color this turn, ...": the color is fixed as each
/// ability resolves, so two activations watch for two colors.
#[test]
fn a_delayed_block_trigger_keeps_the_color_chosen() {
    let boa = CardDefinition::creature(OracleId::new("test-boa"), "Boa", "{0}", &["Snake"], 3, 9)
        .with_ability(
            Ability::activated(
                vec![],
                vec![],
                Effect::seq(vec![
                    Effect::ChooseColor,
                    Effect::delayed(
                        mtg_engine::state::DelayedAt::WheneverThisTurn(Box::new(
                            Trigger::BecomesBlocked {
                                what: ObjectFilter::attached_self(),
                                each_creature: true,
                                by: Some(ObjectFilter::creature().chosen_color()),
                            },
                        )),
                        Effect::Destroy(Objects::Target(0)),
                    ),
                ]),
            )
            .with_text("venom"),
        );
    let blocked_after = |colors: &[Color]| {
        let mut s = Scenario::new()
            .permanent(P0, boa.clone())
            .battlefield(P1, &[GRIZZLY_BEARS])
            .build();
        let boa = s.find_on_battlefield_named(P0, "Boa").unwrap();
        let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
        for color in colors {
            let i = ability_index(&s, boa, "venom");
            s = activate(&s, P0, boa, i, vec![], Payment::default()).unwrap();
            let n = Color::ALL.iter().position(|c| c == color).unwrap();
            s = option(&resolve_top(&s), P0, n);
        }
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        });
        let s = attack(&s, P0, &[boa], P1);
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
        });
        block(&s, P1, bears, boa).stack.len()
    };
    assert_eq!(blocked_after(&[Color::Red]), 0);
    assert_eq!(blocked_after(&[Color::Green]), 1);
    assert_eq!(blocked_after(&[Color::Green, Color::Red]), 1);
}

/// Rules 508.1 / 603.2: "whenever an opponent attacks, that player loses 1
/// life": the attacking player is who the trigger is about.
#[test]
fn rule_508_1_that_player_of_an_attack_is_the_attacking_player() {
    let warden = CardDefinition::enchantment(OracleId::new("test-warden"), "Test Warden", "{0}")
        .with_ability(
            Ability::triggered(
                Trigger::attack(Who::Opponent, 1),
                vec![],
                Effect::LoseLife {
                    player: PlayerRef::Triggering,
                    amount: Amount::Fixed(1),
                },
            )
            .with_text("Whenever an opponent attacks, that player loses 1 life."),
        );
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .permanent(P1, warden)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&attack(&s, P0, &[bears], P1));
    assert_eq!((s.player(P0).life, s.player(P1).life), (19, 20));
}

/// Rules 510.2 / 603.2c: "whenever one or more creatures you control deal
/// combat damage to a player" triggers once for the player, however many
/// creatures dealt it, and is about that player.
#[test]
fn one_or_more_creatures_dealing_damage_trigger_once_for_the_player() {
    let watcher = CardDefinition::enchantment(OracleId::new("test-will"), "Will", "{0}")
        .with_ability(Ability::triggered(
            Trigger::OneOrMoreOnEach(
                EventFilter::player_dealt_damage(Who::Any, Some(true))
                    .source(ObjectFilter::creature().you_control()),
            ),
            vec![],
            Effect::GainLife {
                player: PlayerRef::Triggering,
                amount: Amount::EventAmount,
            },
        ));
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, watcher)
        .battlefield(P0, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .build();
    let team = [
        s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap(),
        s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap(),
    ];
    let s = attack(&s, P0, &team, P1);
    let s = advance_until(&s, |s| s.turn.step == Step::CombatDamage);
    assert_eq!(s.stack.len(), 1);
    assert_eq!(s.player(P1).life, 14);
    assert_eq!(resolve_top(&s).player(P1).life, 20, "2 and 4 damage");
}

/// Rules 508.3b / 303.4e: "whenever enchanted player is attacked": once for
/// the attack, whoever attacks; not for the other player's attack or that
/// player's planeswalker.
#[test]
fn whenever_enchanted_player_is_attacked() {
    let curse = |enchanted: ControllerFilter| {
        CardDefinition::aura_enchanting_player(
            OracleId::new("test-curse"),
            "Test Curse",
            "{0}",
            enchanted,
        )
        .with_ability(Ability::triggered(
            Trigger::AttacksPlayer {
                attacker: Who::Any,
                defender: Who::EnchantedPlayer,
            },
            vec![],
            Effect::gain_life(2),
        ))
    };
    for (enchanted, player, gained) in [
        (ControllerFilter::Opponent, P1, 2),
        (ControllerFilter::You, P0, 0),
    ] {
        let s = Scenario::new()
            .card_in_hand(P0, curse(enchanted))
            .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
            .permanent(P1, test_jace())
            .build();
        let card = s.find_in_hand_named(P0, "Test Curse").unwrap();
        let targets = vec![Target::Player(player)];
        let s = resolve_top(&cast_from(&s, P0, card, targets, Payment::default()).unwrap());
        let s = to_declare_attackers(&s);
        let attackers = [&GRIZZLY_BEARS, &HILL_GIANT].map(|c| bf(&s, P0, c));
        let attacked = attack(&s, P0, &attackers, P1);
        assert_eq!(attacked.stack.len(), usize::from(gained > 0));
        let s2 = to_blockers(&attacked);
        assert_eq!(s2.player(P0).life, 20 + gained);
        let jace = s.find_on_battlefield_named(P1, "Test Jace").unwrap();
        let at_jace = attackers
            .map(|attacker| AttackDeclaration {
                attacker,
                target: AttackTarget::Planeswalker(jace),
            })
            .to_vec();
        let s = act(&s, GameAction::declare_attackers(P0, at_jace).build());
        assert!(s.stack.is_empty(), "a planeswalker is attacked");
    }
}

/// Rule 509.3c: "whenever one or more creatures you control become blocked"
/// triggers once for a block, and not again when another creature comes to
/// block an attacker that's blocked already (one put onto the battlefield
/// blocking it, 509.4), though it has been blocked by a new creature.
#[test]
fn one_or_more_creatures_become_blocked_once_for_a_block() {
    let watcher = |name: &str, what: EventPredicate, life: i32| {
        CardDefinition::creature(OracleId::new(name), name, "{0}", &[], 1, 1).with_ability(
            Ability::triggered(
                Trigger::OneOrMore(EventFilter::new(EventKind::Blocks).with(what)),
                vec![],
                Effect::gain_life(life),
            ),
        )
    };
    let mine = || ObjectFilter::creature().you_control();
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(
            P0,
            watcher("Became", EventPredicate::BecameBlocked(mine()), 1),
        )
        .permanent(
            P0,
            watcher("Blocked", EventPredicate::BlockedCreature(mine()), 10),
        )
        .permanent(
            P1,
            watcher("Not Theirs", EventPredicate::BecameBlocked(mine()), 1),
        )
        .battlefield(P0, &[BEAR_CUB, ENGULFING_SLAGWURM])
        .battlefield(P1, &[BRIMAZ_KING_OF_ORESKOS, SAVANNAH_LIONS])
        .build();
    let wurm = s.find_on_battlefield(P0, &ENGULFING_SLAGWURM).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let brimaz = s.find_on_battlefield(P1, &BRIMAZ_KING_OF_ORESKOS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = attacking(&s, &[wurm, bear]);
    let s = try_declare_blocks(&s, P1, &[(brimaz, wurm), (lions, bear)]).unwrap();
    let s = resolve_stack(&s);
    assert!(
        s.find_in_graveyard(P1, &BRIMAZ_KING_OF_ORESKOS).is_some(),
        "the Slagwurm's trigger resolved"
    );
    // One "became blocked"; blocked twice: by Brimaz, then by its token.
    // The Slagwurm's own triggers gain 3 (Brimaz) and 1 (the token).
    assert_eq!(s.player(P0).life, 20 + 1 + 20 + 4 + 1);
    assert_eq!(s.player(P1).life, 20);
}
