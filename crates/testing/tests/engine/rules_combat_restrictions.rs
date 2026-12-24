//! Combat restrictions and requirements judged on the declaration as a
//! whole (rules 506.5, 508.1c-d, 509.1a-d): attacking or blocking alone,
//! with others, "except by N or more", "blocks if able", "attacks [that
//! planeswalker] if able", attacking only a player who controls something,
//! and costs to attack or block beyond mana.

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

/// A test creature with this power (toughness 2) and these restrictions on
/// itself.
fn restricted(name: &str, power: i32, restrictions: Vec<Restriction>) -> CardDefinition {
    let mut card = CardDefinition::creature(
        OracleId::new(format!("test-{name}")),
        name,
        "{0}",
        &["Test"],
        power,
        2,
    );
    for restriction in restrictions {
        card = card.with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction,
        }));
    }
    card
}

fn attack_with(
    s: &GameState,
    player: PlayerId,
    attacks: &[(ObjectId, PlayerId)],
) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::declare_attackers(
            player,
            attacks
                .iter()
                .map(|(a, p)| AttackDeclaration {
                    attacker: *a,
                    target: AttackTarget::Player(*p),
                })
                .collect(),
        )
        .build(),
        &ApplyFlags::NONE,
    )
}

fn block_with(s: &GameState, blocks: &[(ObjectId, ObjectId)]) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::declare_blockers(
            P1,
            blocks
                .iter()
                .map(|(blocker, attacker)| BlockDeclaration {
                    blocker: *blocker,
                    attacker: *attacker,
                })
                .collect(),
        )
        .build(),
        &ApplyFlags::NONE,
    )
}

/// P0 attacks P1 with `attackers`; P1 is asked to declare blockers.
fn to_blockers(s: &GameState, attackers: &[ObjectId]) -> GameState {
    let s = attack(s, P0, attackers, P1);
    advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    })
}

fn named(s: &GameState, player: PlayerId, name: &str) -> ObjectId {
    s.find_on_battlefield_named(player, name).unwrap()
}

// ----- Attacking --------------------------------------------------------------

/// Rules 506.5 / 508.1c: "can't attack alone" is judged on the declaration
/// as a whole.
#[test]
fn a_creature_that_cant_attack_alone() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(
            P0,
            restricted("Loner", 2, vec![Restriction::cant_attack_alone()]),
        )
        .battlefield(P0, &[BEAR_CUB])
        .build();
    let loner = named(&s, P0, "Loner");
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(matches!(
        attack_with(&s, P0, &[(loner, P1)]),
        Err(InvalidAction::IllegalAttacker { object, .. }) if object == loner
    ));
    assert!(attack_with(&s, P0, &[(loner, P1), (bear, P1)]).is_ok());
    assert!(attack_with(&s, P0, &[(bear, P1)]).is_ok());
}

/// Rule 508.1c: "can't attack unless at least two other creatures attack".
#[test]
fn a_creature_that_cant_attack_unless_two_others_attack() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(
            P0,
            restricted(
                "Conscript",
                2,
                vec![Restriction::CantAttackUnlessOthersAttack {
                    at_least: 2,
                    others: ObjectFilter::creature(),
                }],
            ),
        )
        .battlefield(P0, &[BEAR_CUB, BEAR_CUB])
        .build();
    let conscript = named(&s, P0, "Conscript");
    let bears = s.find_all_on_battlefield(P0, &BEAR_CUB);
    assert!(attack_with(&s, P0, &[(conscript, P1), (bears[0], P1)]).is_err());
    assert!(attack_with(&s, P0, &[(conscript, P1), (bears[0], P1), (bears[1], P1)]).is_ok());
}

/// "With greater power" than this creature, as the declaration is checked
/// (rule 608.2h).
fn greater_power() -> ObjectFilter {
    ObjectFilter::creature().min_power_amount(Amount::Plus(
        Box::new(Amount::Quantity {
            of: Objects::This,
            what: Quantity::Power,
        }),
        1,
    ))
}

/// Rule 508.1c: "can't attack unless a creature with greater power also
/// attacks".
#[test]
fn a_creature_that_cant_attack_unless_a_bigger_one_attacks() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(
            P0,
            restricted(
                "Okk",
                4,
                vec![Restriction::CantAttackUnlessOthersAttack {
                    at_least: 1,
                    others: greater_power(),
                }],
            ),
        )
        .permanent(P0, restricted("Big", 5, vec![]))
        .battlefield(P0, &[BEAR_CUB])
        .build();
    let okk = named(&s, P0, "Okk");
    let big = named(&s, P0, "Big");
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(attack_with(&s, P0, &[(okk, P1), (bear, P1)]).is_err());
    assert!(attack_with(&s, P0, &[(okk, P1), (big, P1)]).is_ok());
}

/// Rules 506.5 / 508.1c: "can only attack alone".
#[test]
fn a_creature_that_can_only_attack_alone() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(
            P0,
            restricted("Errant", 2, vec![Restriction::AttacksOnlyAlone]),
        )
        .battlefield(P0, &[BEAR_CUB])
        .build();
    let errant = named(&s, P0, "Errant");
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(attack_with(&s, P0, &[(errant, P1), (bear, P1)]).is_err());
    assert!(attack_with(&s, P0, &[(errant, P1)]).is_ok());
    assert!(attack_with(&s, P0, &[(bear, P1)]).is_ok());
}

/// Rule 508.1d: requirements are obeyed as far as restrictions allow. A
/// creature that attacks each combat if able but can't attack alone needn't
/// attack on its own; with another creature able to attack, attacking with
/// both obeys the requirement, so the player must.
#[test]
fn a_requirement_obeyed_as_far_as_a_whole_declaration_restriction_allows() {
    let flunky = || {
        restricted(
            "Flunky",
            2,
            vec![
                Restriction::cant_attack_alone(),
                Restriction::AttacksEachCombatIfAble,
            ],
        )
    };
    let alone = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, flunky())
        .build();
    assert!(attack_with(&alone, P0, &[]).is_ok());

    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, flunky())
        .battlefield(P0, &[BEAR_CUB])
        .build();
    let flunky = named(&s, P0, "Flunky");
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(matches!(
        attack_with(&s, P0, &[]),
        Err(InvalidAction::IllegalAttacker { object, .. }) if object == flunky
    ));
    assert!(attack_with(&s, P0, &[(bear, P1)]).is_err());
    assert!(attack_with(&s, P0, &[(flunky, P1), (bear, P1)]).is_ok());
}

/// Rule 508.1c: "can't attack unless defending player controls an Island".
#[test]
fn a_creature_that_cant_attack_unless_the_defending_player_controls_an_island() {
    let serpent = || {
        restricted(
            "Serpent",
            2,
            vec![Restriction::cant_attack_unless_defending_player_controls(
                ObjectFilter::permanent().subtype("Island"),
            )],
        )
    };
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, serpent())
        .battlefield(P0, &[ISLAND])
        .build();
    let id = named(&s, P0, "Serpent");
    assert!(matches!(
        attack_with(&s, P0, &[(id, P1)]),
        Err(InvalidAction::IllegalAttacker { .. })
    ));
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, serpent())
        .battlefield(P1, &[ISLAND])
        .build();
    let id = named(&s, P0, "Serpent");
    assert!(attack_with(&s, P0, &[(id, P1)]).is_ok());
}

/// Rule 508.1d: "attacks [that planeswalker] if able", from the
/// planeswalker's resolved ability (the planeswalker is its source, "this"):
/// the creature must attack it rather than the player while it can.
#[test]
fn a_creature_that_attacks_a_planeswalker_if_able() {
    let taunter = CardDefinition::planeswalker(
        OracleId::new("test-taunter"),
        "Test Taunter",
        "{0}",
        "Gideon",
        3,
    )
    .with_ability(Ability::loyalty(
        1,
        vec![TargetSpec::creature().opponent_controls()],
        Effect::for_the_rest_of_the_game(Effect::restrict(
            Objects::Target(0),
            Restriction::AttacksPlaneswalkerIfAble(ObjectFilter::attached_self()),
        )),
    ));
    let before = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P1, taunter.clone())
        .battlefield(P0, &[BEAR_CUB])
        .build();
    let bear = before.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    // Before the ability: attacking the player is fine.
    assert!(attack_with(&before, P0, &[(bear, P1)]).is_ok());
    let told = Scenario::new()
        .active_player(P1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .permanent(P1, taunter)
        .battlefield(P0, &[BEAR_CUB])
        .build();
    let taunter = named(&told, P1, "Test Taunter");
    let bear = told.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let told = act(
        &told,
        GameAction::activate(P1, taunter, 0)
            .targets(vec![Target::Object(bear)])
            .build(),
    );
    let told = resolve_top(&told);
    let s = advance_until(&told, |s| {
        s.turn.active_player == P0 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(matches!(
        attack_with(&s, P0, &[(bear, P1)]),
        Err(InvalidAction::IllegalAttacker { object, .. }) if object == bear
    ));
    assert!(attack_with(&s, P0, &[]).is_err());
    let at_taunter = apply(
        &s,
        GameAction::declare_attackers(
            P0,
            vec![AttackDeclaration {
                attacker: bear,
                target: AttackTarget::Planeswalker(taunter),
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(at_taunter.is_ok());
}

/// Rule 508.1c: "creatures can't attack you or planeswalkers you control":
/// neither the player nor their planeswalkers may be attacked.
#[test]
fn cant_attack_a_player_or_their_planeswalkers() {
    let walker = CardDefinition::planeswalker(
        OracleId::new("test-walker"),
        "Test Walker",
        "{0}",
        "Gideon",
        3,
    );
    let ward = CardDefinition::enchantment(OracleId::new("test-ward"), "Test Ward", "{0}")
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::creature().opponent_controls(),
            restriction: Restriction::cant_attack_player_or_planeswalkers(Who::You),
        }));
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P1, walker)
        .battlefield(P0, &[BEAR_CUB])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let walker = named(&s, P1, "Test Walker");
    let at_walker = |s: &GameState| {
        apply(
            s,
            GameAction::declare_attackers(
                P0,
                vec![AttackDeclaration {
                    attacker: bear,
                    target: AttackTarget::Planeswalker(walker),
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(at_walker(&s).is_ok());
    let warded = Scenario::new().permanent(P1, ward).add_to(&s);
    assert!(at_walker(&warded).is_err());
    assert!(attack_with(&warded, P0, &[(bear, P1)]).is_err());
    assert!(attack_with(&warded, P0, &[]).is_ok());
}

/// Rules 508.1b-c: "creatures your opponents control can't attack Jaces you
/// control": the player and their other planeswalkers may be attacked.
#[test]
fn cant_attack_some_planeswalkers() {
    let walker = |name: &str, subtype: &str| {
        let id = OracleId::new(format!("test-{subtype}"));
        CardDefinition::planeswalker(id, name, "{0}", subtype, 3)
    };
    let ward = CardDefinition::enchantment(OracleId::new("test-ward"), "Test Ward", "{0}")
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::creature().opponent_controls(),
            restriction: Restriction::CantAttackPermanent(
                ObjectFilter::permanent().subtype("Jace").you_control(),
            ),
        }));
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P1, walker("Test Jace", "Jace"))
        .permanent(P1, walker("Test Gideon", "Gideon"))
        .battlefield(P0, &[BEAR_CUB])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let jace = AttackTarget::Planeswalker(named(&s, P1, "Test Jace"));
    let gideon = AttackTarget::Planeswalker(named(&s, P1, "Test Gideon"));
    let offered = |s: &GameState| queries::attack_options(s, P0)[0].targets.clone();
    assert_eq!(offered(&s), vec![AttackTarget::Player(P1), jace, gideon]);

    let s = Scenario::new().permanent(P1, ward).add_to(&s);
    assert_eq!(offered(&s), vec![AttackTarget::Player(P1), gideon]);
    let at = |target| {
        let attack = vec![AttackDeclaration {
            attacker: bear,
            target,
        }];
        apply(
            &s,
            GameAction::declare_attackers(P0, attack).build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(at(jace).is_err());
    assert!(at(gideon).is_ok());
    assert!(at(AttackTarget::Player(P1)).is_ok());
}

/// Rules 508.1b / 506.2: "each opponent who attacked you or a planeswalker
/// you control this turn can't cast spells" looks back at the attack: a
/// planeswalker counts by the player who controlled it as it was attacked.
#[test]
fn an_opponent_who_attacked_you_or_your_planeswalker_this_turn() {
    let walker = CardDefinition::planeswalker(
        OracleId::new("test-walker"),
        "Test Walker",
        "{0}",
        "Gideon",
        3,
    );
    let silence = CardDefinition::enchantment(OracleId::new("test-silence"), "Test Silence", "{0}")
        .with_ability(Ability::as_long_as(
            Condition::happened_this_turn(
                EventFilter::attacked(Who::Opponent)
                    .with(EventPredicate::AttackedPlayerOrTheirPlaneswalker(Who::You)),
            ),
            StaticAbility::CantCast {
                spells: ObjectFilter::spell(),
                casters: Who::Opponent,
            },
        ));
    let quick = CardDefinition::instant(OracleId::new("test-quick"), "Test Quick", "{0}")
        .spell(vec![], Effect::gain_life(1));
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P1, walker)
        .permanent(P1, silence)
        .card_in_hand(P0, quick)
        .battlefield(P0, &[BEAR_CUB])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let walker = named(&s, P1, "Test Walker");
    let quick = s.find_in_hand_named(P0, "Test Quick").unwrap();
    let cast = |s: &GameState| cast_from(s, P0, quick, vec![], Payment::from_pool());
    // No attack: P0 may cast.
    assert!(cast(&attack_with(&s, P0, &[]).unwrap()).is_ok());
    // Attacking the planeswalker P1 controls.
    let attacked = apply(
        &s,
        GameAction::declare_attackers(
            P0,
            vec![AttackDeclaration {
                attacker: bear,
                target: AttackTarget::Planeswalker(walker),
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert!(cast(&attacked).is_err());
    // Attacking P1.
    assert!(cast(&attack_with(&s, P0, &[(bear, P1)]).unwrap()).is_err());
}

// ----- Blocking ---------------------------------------------------------------

/// Rules 506.5 / 509.1b: "can't block alone".
#[test]
fn a_creature_that_cant_block_alone() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB, BEAR_CUB])
        .permanent(
            P1,
            restricted("Loner", 2, vec![Restriction::cant_block_alone()]),
        )
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let attackers = s.find_all_on_battlefield(P0, &BEAR_CUB);
    let loner = named(&s, P1, "Loner");
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = to_blockers(&s, &attackers);
    assert!(matches!(
        block_with(&s, &[(loner, attackers[0])]),
        Err(InvalidAction::IllegalBlocker { object, .. }) if object == loner
    ));
    // Another blocker, even of another attacker, is enough.
    assert!(block_with(&s, &[(loner, attackers[0]), (bear, attackers[1])]).is_ok());
    assert!(block_with(&s, &[(bear, attackers[0])]).is_ok());
}

/// Rule 509.1b: "can't block unless a creature with greater power also
/// blocks".
#[test]
fn a_creature_that_cant_block_unless_a_bigger_one_blocks() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB])
        .permanent(
            P1,
            restricted(
                "Okk",
                4,
                vec![Restriction::CantBlockUnlessOthersBlock {
                    at_least: 1,
                    others: greater_power(),
                }],
            ),
        )
        .permanent(P1, restricted("Big", 5, vec![]))
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let attacker = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let okk = named(&s, P1, "Okk");
    let big = named(&s, P1, "Big");
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = to_blockers(&s, &[attacker]);
    assert!(block_with(&s, &[(okk, attacker), (bear, attacker)]).is_err());
    assert!(block_with(&s, &[(okk, attacker), (big, attacker)]).is_ok());
}

/// Rule 509.1b: "can't be blocked except by three or more creatures".
#[test]
fn a_creature_that_cant_be_blocked_except_by_three_or_more() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(
            P0,
            restricted("Colossus", 8, vec![Restriction::MinBlockers(3)]),
        )
        .battlefield(P1, &[BEAR_CUB, BEAR_CUB, BEAR_CUB])
        .build();
    let colossus = named(&s, P0, "Colossus");
    let bears = s.find_all_on_battlefield(P1, &BEAR_CUB);
    let s = to_blockers(&s, &[colossus]);
    assert!(block_with(&s, &[(bears[0], colossus), (bears[1], colossus)]).is_err());
    let blocked = block_with(
        &s,
        &[
            (bears[0], colossus),
            (bears[1], colossus),
            (bears[2], colossus),
        ],
    )
    .unwrap();
    assert!(blocked.object(colossus).unwrap().blocked);
    assert!(block_with(&s, &[]).is_ok());
}

/// Rule 509.1c: "target creature blocks this turn if able" (any attacker),
/// from a resolved effect.
#[test]
fn a_creature_that_blocks_this_turn_if_able() {
    let provocateur =
        CardDefinition::artifact(OracleId::new("test-provocateur"), "Provocateur", "{0}")
            .with_ability(Ability::activated(
                vec![],
                vec![TargetSpec::creature()],
                Effect::restrict(Objects::Target(0), Restriction::BlocksIfAble),
            ));
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, BEAR_CUB])
        .permanent(P0, provocateur)
        .battlefield(P1, &[BEAR_CUB, BEAR_CUB])
        .build();
    let attackers = s.find_all_on_battlefield(P0, &BEAR_CUB);
    let blockers = s.find_all_on_battlefield(P1, &BEAR_CUB);
    let provocateur = named(&s, P0, "Provocateur");
    let s = act(
        &s,
        GameAction::activate(P0, provocateur, 0)
            .targets(vec![Target::Object(blockers[0])])
            .build(),
    );
    let s = resolve_top(&s);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = to_blockers(&s, &attackers);
    assert!(block_with(&s, &[]).is_err());
    assert!(block_with(&s, &[(blockers[1], attackers[0])]).is_err());
    // Either attacker will do.
    assert!(block_with(&s, &[(blockers[0], attackers[1])]).is_ok());
    assert!(block_with(&s, &[(blockers[0], attackers[0])]).is_ok());
}

/// Rules 509.1a / 509.1c: "can block any number of creatures this turn. It
/// blocks each attacking creature this turn if able."
#[test]
fn a_creature_that_blocks_each_attacker_if_able() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB, BEAR_CUB, BEAR_CUB])
        .permanent(
            P1,
            restricted(
                "Glory",
                2,
                vec![
                    Restriction::BlockAnyNumber,
                    Restriction::BlocksEachIfAble(ObjectFilter::creature()),
                ],
            ),
        )
        .build();
    let attackers = s.find_all_on_battlefield(P0, &BEAR_CUB);
    let glory = named(&s, P1, "Glory");
    let s = to_blockers(&s, &attackers);
    assert!(block_with(&s, &[(glory, attackers[0]), (glory, attackers[1])]).is_err());
    let s = block_with(
        &s,
        &[
            (glory, attackers[0]),
            (glory, attackers[1]),
            (glory, attackers[2]),
        ],
    )
    .unwrap();
    assert_eq!(s.object(glory).unwrap().blocking.len(), 3);
}

// ----- Costs --------------------------------------------------------------------

/// Rule 509.1d: "can't block creatures with power 3 or greater unless you
/// pay {1}": a cost for blocking such an attacker only; 509.1c: a creature
/// needn't pay to obey a requirement.
#[test]
fn a_cost_to_block_depending_on_the_attacker() {
    let hipparion = restricted("Hipparion", 1, vec![]).with_ability(Ability::Static(
        StaticAbility::cost_to_block(
            ObjectFilter::attached_self(),
            ManaCost::parse("{1}").unwrap(),
        )
        .blocking(ObjectFilter::creature().min_power(3)),
    ));
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB])
        .permanent(P0, restricted("Big", 3, vec![]))
        .permanent(P1, hipparion)
        .battlefield(P1, &[FOREST])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let big = named(&s, P0, "Big");
    let hipparion = named(&s, P1, "Hipparion");
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let s = to_blockers(&s, &[bear, big]);
    // Blocking the Bear Cub is free.
    assert!(block_with(&s, &[(hipparion, bear)]).is_ok());
    // Blocking the 3-power creature costs {1}.
    assert!(matches!(
        block_with(&s, &[(hipparion, big)]),
        Err(InvalidAction::CannotPayCost { .. })
    ));
    let paid = apply(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: hipparion,
                attacker: big,
            }],
        )
        .payment(Payment::tap(&[forest]))
        .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert!(paid.object(forest).unwrap().tapped);
    assert!(paid.object(big).unwrap().blocked);
}

/// Rule 508.1h: "can't attack unless you sacrifice two Islands": a non-mana
/// cost to attack, paid with the declaration; 508.1d: a creature that must
/// attack needn't pay it.
#[test]
fn a_sacrifice_as_a_cost_to_attack() {
    let leviathan = restricted("Leviathan", 10, vec![]).with_ability(Ability::Static(
        StaticAbility::cost_to_attack(ObjectFilter::attached_self(), Who::Any, ManaCost::default())
            .or_planeswalkers()
            .with_other_costs(vec![
                Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Island")),
                Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Island")),
            ]),
    ));
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, leviathan)
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND])
        .build();
    let leviathan = named(&s, P0, "Leviathan");
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let declare = |payment: Payment| {
        apply(
            &s,
            GameAction::declare_attackers(
                P0,
                vec![AttackDeclaration {
                    attacker: leviathan,
                    target: AttackTarget::Player(P1),
                }],
            )
            .payment(payment)
            .build(),
            &ApplyFlags::NONE,
        )
    };
    let sacrifice = |ids: &[ObjectId]| Payment {
        additional: ids.iter().map(|i| AdditionalCost::Sacrifice(*i)).collect(),
        ..Payment::default()
    };
    assert!(declare(Payment::default()).is_err());
    assert!(declare(sacrifice(&islands[..1])).is_err());
    let s = declare(sacrifice(&islands[..2])).unwrap();
    assert!(s.object(leviathan).unwrap().is_attacking());
    assert_eq!(s.find_all_on_battlefield(P0, &ISLAND).len(), 1);
    assert_eq!(s.player(P0).graveyard.len(), 2);
}

/// Rule 509.1b: "can't be blocked unless all creatures defending player
/// controls block it": two of three blockers can't; all three can, and so
/// can none.
#[test]
fn rule_509_1b_cant_be_blocked_unless_all_creatures_block_it() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(
            P0,
            restricted("Kraken", 8, vec![Restriction::CantBeBlockedUnlessAllBlock]),
        )
        .battlefield(P1, &[BEAR_CUB, BEAR_CUB, BEAR_CUB])
        .build();
    let kraken = named(&s, P0, "Kraken");
    let bears = s.find_all_on_battlefield(P1, &BEAR_CUB);
    let s = to_blockers(&s, &[kraken]);
    assert!(block_with(&s, &[(bears[0], kraken), (bears[1], kraken)]).is_err());
    let blocked = block_with(
        &s,
        &[(bears[0], kraken), (bears[1], kraken), (bears[2], kraken)],
    )
    .unwrap();
    assert!(blocked.object(kraken).unwrap().blocked);
    assert!(block_with(&s, &[]).is_ok());
}

/// Rules 608.2h / 611.2c: "other creatures that player controls can't block
/// this turn", given as a spell resolves: the target creature (and "that
/// player", its controller then) are the ones chosen, so the target may
/// still block, while every other creature that player controls can't,
/// one that came under their control later included.
#[test]
fn rule_611_2c_a_granted_restriction_names_the_spells_target_as_it_resolved() {
    let mark = CardDefinition::sorcery(OracleId::new("test-mark"), "Mark", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::creature()
                .controlled_by_target_or_its_controller(0)
                .other_than_target(0),
            restriction: Restriction::CantBlock,
        })]),
    );
    let attacker =
        CardDefinition::creature(OracleId::new("test-attacker"), "Attacker", "{0}", &[], 2, 2);
    let gift = CardDefinition::creature(OracleId::new("test-gift"), "Gift", "{0}", &[], 1, 1);
    let marked = CardDefinition::creature(OracleId::new("test-marked"), "Marked", "{0}", &[], 1, 1);
    let bystander = CardDefinition::creature(
        OracleId::new("test-bystander"),
        "Bystander",
        "{0}",
        &[],
        1,
        1,
    );
    let s = Scenario::new()
        .permanent(P0, attacker)
        .permanent(P0, gift)
        .permanent(P1, marked)
        .permanent(P1, bystander)
        .card_in_hand(P0, mark)
        .hand(P0, &[HARMLESS_OFFERING])
        .mana(P0, ManaType::Red, 3)
        .build();
    let id = |s: &GameState, p, name: &str| s.find_on_battlefield(p, &OracleId::new(name)).unwrap();
    let marked = id(&s, P1, "test-marked");
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("test-mark"),
        vec![Target::Object(marked)],
        Payment::default(),
    ));
    let gift = id(&s, P0, "test-gift");
    let s = give_away(&s, P0, gift);
    let attacker = id(&s, P0, "test-attacker");
    let bystander = id(&s, P1, "test-bystander");
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[attacker], P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(bystander, attacker)]).is_err());
    assert!(
        try_declare_blocks(&s, P1, &[(gift, attacker)]).is_err(),
        "arrived later"
    );
    assert!(
        try_declare_blocks(&s, P1, &[(marked, attacker)]).is_ok(),
        "the target"
    );
}

/// Rule 509.1a: "can block an additional creature each combat for each
/// Equipment attached to this creature" counts the Equipment as blockers
/// are declared.
#[test]
fn rule_509_1a_block_additional_for_each_equipment_attached() {
    let legion = || {
        restricted(
            "Legion",
            4,
            vec![Restriction::BlockAdditional(Amount::Aggregate {
                over: Objects::Matching(
                    ObjectFilter::permanent()
                        .subtype("Equipment")
                        .attached_to_this(),
                ),
                what: Aggregate::Count,
            })],
        )
    };
    for (equipment, blocks) in [(0, 1), (1, 2), (2, 3)] {
        let mut scenario = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[BEAR_CUB, BEAR_CUB, BEAR_CUB])
            .permanent(P1, legion());
        for _ in 0..equipment {
            scenario = scenario.attached(P1, &SHORT_SWORD, P1, &OracleId::new("test-Legion"));
        }
        let s = scenario.build();
        let attackers = s.find_all_on_battlefield(P0, &BEAR_CUB);
        let legion = named(&s, P1, "Legion");
        let s = to_blockers(&s, &attackers);
        let pairs: Vec<_> = attackers.iter().map(|a| (legion, *a)).collect();
        assert!(
            block_with(&s, &pairs[..blocks]).is_ok(),
            "{equipment} Equipment"
        );
        if blocks < 3 {
            assert!(block_with(&s, &pairs[..blocks + 1]).is_err());
        }
    }
}

/// Rules 508.1c / 122.1f: "can't attack unless defending player is
/// poisoned": one poison counter is enough.
#[test]
fn rule_508_1c_cant_attack_unless_defending_player_is_poisoned() {
    let seeker = restricted(
        "Seeker",
        5,
        vec![Restriction::CantAttackUnlessDefendingPlayer(
            Condition::AmountAtLeast {
                amount: Amount::poison_counters(PlayerRef::Controller),
                n: 1,
            },
        )],
    );
    let sting = CardDefinition::instant(OracleId::new("test-sting"), "Sting", "{0}")
        .spell(vec![], Effect::poison_counters(PlayerRef::EachOpponent, 1));
    let s = Scenario::new()
        .permanent(P0, seeker)
        .card_in_hand(P0, sting)
        .build();
    let id = named(&s, P0, "Seeker");
    let attacking = to_declare_attackers(&s);
    assert!(matches!(
        attack_with(&attacking, P0, &[(id, P1)]),
        Err(InvalidAction::IllegalAttacker { .. })
    ));
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("test-sting"),
        vec![],
        Payment::default(),
    ));
    assert_eq!(s.player(P1).poison(), 1);
    let s = to_declare_attackers(&s);
    assert!(attack_with(&s, P0, &[(id, P1)]).is_ok());
}

/// Rule 508.1d: "if a creature an opponent controls attacks, all creatures
/// that opponent controls attack if able": attacking with none is legal;
/// once one attacks, every other one that can must.
#[test]
fn rule_508_1d_all_attack_if_able_if_any_attacks() {
    let toll = CardDefinition::enchantment(OracleId::new("test-toll"), "Toll", "{0}").with_ability(
        Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::creature().opponent_controls(),
            restriction: Restriction::AttacksIfAbleIfAnyAttacks(
                ObjectFilter::creature().opponent_controls(),
            ),
        }),
    );
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB, BEAR_CUB])
        .permanent(P0, restricted("Pacifist", 2, vec![Restriction::CantAttack]))
        .permanent(P1, toll)
        .build();
    let bears = s.find_all_on_battlefield(P0, &BEAR_CUB);
    assert!(attack_with(&s, P0, &[]).is_ok());
    assert!(matches!(
        attack_with(&s, P0, &[(bears[0], P1)]),
        Err(InvalidAction::IllegalAttacker { .. })
    ));
    assert!(attack_with(&s, P0, &[(bears[0], P1), (bears[1], P1)]).is_ok());
}

/// "Can't attack or block unless you tap an untapped creature you control
/// not declared as an attacking or blocking creature this combat."
fn hollow(name: &str) -> CardDefinition {
    let tap = || {
        vec![Cost::tap_matching(
            ObjectFilter::creature()
                .you_control()
                .declared_this_combat(false),
            1,
        )]
    };
    restricted(name, 4, vec![])
        .with_ability(Ability::Static(
            StaticAbility::cost_to_attack(
                ObjectFilter::attached_self(),
                Who::Any,
                ManaCost::default(),
            )
            .or_planeswalkers()
            .with_other_costs(tap()),
        ))
        .with_ability(Ability::Static(
            StaticAbility::cost_to_block(ObjectFilter::attached_self(), ManaCost::default())
                .with_other_costs(tap()),
        ))
}

fn tapping(ids: &[ObjectId]) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Tap(ids.to_vec())],
        ..Payment::default()
    }
}

/// Rule 508.1h: a cost to attack paid by tapping a creature that isn't
/// attacking: not one being declared, itself included; two attackers with
/// such a cost each take one.
#[test]
fn rule_508_1h_tapping_a_creature_that_isnt_attacking() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, hollow("One"))
        .permanent(P0, hollow("Two"))
        .battlefield(P0, &[BEAR_CUB, BEAR_CUB, BEAR_CUB])
        .build();
    let (one, two) = (named(&s, P0, "One"), named(&s, P0, "Two"));
    let bears = s.find_all_on_battlefield(P0, &BEAR_CUB);
    let action = |attackers: &[ObjectId], payment: Payment| {
        GameAction::declare_attackers(
            P0,
            attackers
                .iter()
                .map(|a| AttackDeclaration {
                    attacker: *a,
                    target: AttackTarget::Player(P1),
                })
                .collect(),
        )
        .payment(payment)
        .build()
    };
    let declare = |attackers: &[ObjectId], taps: &[ObjectId]| {
        apply(&s, action(attackers, tapping(taps)), &ApplyFlags::NONE)
    };
    // What a client is told.
    let costs = queries::declaration_costs(&s, &action(&[one, bears[0]], Payment::default()));
    assert_eq!(costs.len(), 1);
    assert_eq!(costs[0].candidates, vec![two, bears[1], bears[2]]);
    assert!(queries::declaration_costs(&s, &action(&[bears[0]], Payment::default())).is_empty());

    assert!(try_declare_attack(&s, P0, &[one], P1).is_err());
    assert!(declare(&[one], &[one]).is_err());
    assert!(declare(&[one, bears[0]], &[bears[0]]).is_err());
    assert!(declare(&[one], &[bears[0], bears[1]]).is_err());
    let next = declare(&[one, bears[0]], &[bears[1]]).unwrap();
    assert!(next.object(bears[1]).unwrap().tapped);
    assert!(next.object(one).unwrap().is_attacking());
    // Two such costs: two creatures.
    assert!(declare(&[one, two], &[bears[0]]).is_err());
    assert!(declare(&[one, two], &[bears[0], bears[0]]).is_err());
    assert!(declare(&[one, two], &[bears[0], bears[1], bears[2]]).is_err());
    let next = declare(&[one, two], &[bears[0], bears[1]]).unwrap();
    assert!(next.object(bears[1]).unwrap().tapped);
    assert!(!next.object(bears[2]).unwrap().tapped);
}

/// Rule 509.1d: the same to block.
#[test]
fn rule_509_1d_tapping_a_creature_that_isnt_blocking() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB])
        .permanent(P1, hollow("One"))
        .battlefield(P1, &[BEAR_CUB, BEAR_CUB])
        .build();
    let attacker = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let one = named(&s, P1, "One");
    let bears = s.find_all_on_battlefield(P1, &BEAR_CUB);
    let s = to_blockers(&s, &[attacker]);
    let declare = |blockers: &[ObjectId], taps: &[ObjectId]| {
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                blockers
                    .iter()
                    .map(|b| BlockDeclaration {
                        blocker: *b,
                        attacker,
                    })
                    .collect(),
            )
            .payment(tapping(taps))
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(try_declare_blocks(&s, P1, &[(one, attacker)]).is_err());
    assert!(declare(&[one, bears[0]], &[bears[0]]).is_err());
    let next = declare(&[one, bears[0]], &[bears[1]]).unwrap();
    assert!(next.object(bears[1]).unwrap().tapped);
    assert_eq!(next.object(one).unwrap().blocking, vec![attacker]);
}

/// Rules 107.3a / 608.2h / 611.2c: "this turn, creatures can't attack (or
/// block) unless their controller pays {X} for each": the X announced, for
/// every player's creatures, later arrivals too; at X = 0 the cost is still
/// there, so an attack is no longer required (508.1d; War Tax's ruling).
#[test]
fn rule_508_1h_a_cost_of_the_x_announced_this_turn() {
    let tax = CardDefinition::enchantment(OracleId::new("test-tax"), "Tax", "{0}").with_ability(
        Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{X}").unwrap())],
            vec![],
            Effect::grant_player_abilities(vec![
                Ability::Static(
                    StaticAbility::cost_to_attack(
                        ObjectFilter::creature(),
                        Who::Any,
                        ManaCost::parse("{X}").unwrap(),
                    )
                    .or_planeswalkers()
                    .with_x_is(Amount::X),
                ),
                Ability::Static(
                    StaticAbility::cost_to_block(
                        ObjectFilter::creature(),
                        ManaCost::parse("{X}").unwrap(),
                    )
                    .with_x_is(Amount::X),
                ),
            ]),
        ),
    );
    let s = Scenario::new()
        .permanent(P1, tax)
        .permanent(
            P0,
            restricted("Eager", 2, vec![Restriction::AttacksEachCombatIfAble]),
        )
        .battlefield(P0, &[BEAR_CUB, FOREST, FOREST, FOREST, FOREST])
        .battlefield(P1, &[BEAR_CUB, FOREST, FOREST, FOREST, FOREST])
        .build();
    let tax = named(&s, P1, "Tax");
    let lands = |s: &GameState, p| s.find_all_on_battlefield(p, &FOREST);
    let taxed = |x: usize| {
        let s = act(&s, GameAction::pass(P0));
        let payment = Payment::tap(&lands(&s, P1)[..x]);
        let s = resolve_top(&activate_x(&s, P1, tax, 0, vec![], payment, x as u32).unwrap());
        to_declare_attackers(&s)
    };
    let eager = named(&s, P0, "Eager");
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let declare = |s: &GameState, attackers: &[ObjectId], paying: usize| {
        apply(
            s,
            GameAction::declare_attackers(
                P0,
                attackers
                    .iter()
                    .map(|a| AttackDeclaration {
                        attacker: *a,
                        target: AttackTarget::Player(P1),
                    })
                    .collect(),
            )
            .payment(Payment::tap(&lands(s, P0)[..paying]))
            .build(),
            &ApplyFlags::NONE,
        )
    };
    // Untaxed, Eager must attack.
    assert!(declare(&to_declare_attackers(&s), &[], 0).is_err());
    let s = taxed(2);
    assert!(declare(&s, &[], 0).is_ok());
    assert!(declare(&s, &[eager, bear], 2).is_err());
    let s = declare(&s, &[eager, bear], 4).unwrap();
    let s = to_declare_blockers(&s);
    let blocker = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let blocks = |paying: usize| {
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker,
                    attacker: bear,
                }],
            )
            .payment(Payment::tap(
                &lands(&s, P1)
                    .into_iter()
                    .filter(|l| !s.object(*l).unwrap().tapped)
                    .take(paying)
                    .collect::<Vec<_>>(),
            ))
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(blocks(0).is_err());
    assert!(blocks(2).is_ok());
    // X = 0.
    let s = taxed(0);
    assert!(declare(&s, &[], 0).is_ok());
    assert!(declare(&s, &[eager], 0).is_ok());
}
