//! Declaring attackers: costs to attack (rules 508.1d, 508.1h-j) and
//! attack requirements.

use crate::cards::ids::*;

use crate::common::*;

use mtg_engine::*;

fn declare(
    s: &GameState,
    attackers: &[ObjectId],
    payment: Payment,
) -> Result<GameState, InvalidAction> {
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
        .payment(payment)
        .build(),
        &ApplyFlags::NONE,
    )
}

fn propaganda() -> GameState {
    Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB, BEAR_CUB, FOREST, FOREST, FOREST])
        .battlefield(P1, &[PROPAGANDA])
        .build()
}

#[test]
fn propaganda_attacking_costs_two_per_creature() {
    let s = propaganda();
    let bears = s.find_all_on_battlefield(P0, &BEAR_CUB);
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    // Rule 508.1j: the total cost must be paid in full.
    assert!(matches!(
        declare(&s, &bears, Payment::tap(&forests)),
        Err(InvalidAction::CannotPayCost { .. })
    ));
    assert!(declare(&s, &bears[..1], Payment::default()).is_err());
    // Rules 508.1h-i: {2} for the one attacker, paid by tapping two Forests
    // for mana as part of the declaration.
    let next = declare(&s, &bears[..1], Payment::tap(&forests[..2])).unwrap();
    assert!(next.object(bears[0]).unwrap().is_attacking());
    assert!(next.object(forests[0]).unwrap().tapped && next.object(forests[1]).unwrap().tapped);
    assert!(!next.object(forests[2]).unwrap().tapped);
    // Not attacking costs nothing.
    assert!(declare(&s, &[], Payment::default()).is_ok());
}

/// "Test Trove": "Each opponent must attack you or a planeswalker you
/// control with at least one creature each combat if able."
fn trove() -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("test-trove"), "Test Trove", "{0}").with_ability(
        Ability::Static(StaticAbility::must_attack_with_at_least_one(
            Who::Opponent,
            Who::You,
        )),
    )
}

/// Rule 508.1d (Trove of Temptation): one requirement on the whole
/// declaration: declaring no attackers disobeys it while a creature could
/// attack; one attacker obeys it, the others needn't attack.
#[test]
fn rule_508_1d_a_requirement_to_attack_with_at_least_one_creature() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB, BEAR_CUB])
        .permanent(P1, trove())
        .build();
    let bears = s.find_all_on_battlefield(P0, &BEAR_CUB);
    assert!(matches!(
        declare(&s, &[], Payment::default()),
        Err(InvalidAction::IllegalAttacker { .. })
    ));
    assert!(declare(&s, &bears[..1], Payment::default()).is_ok());
    assert!(declare(&s, &bears, Payment::default()).is_ok());
}

/// Rule 508.1d: the requirement is the opponents', not its controller's,
/// and asks nothing of a player whose creatures can't attack, or could
/// only by paying a cost (508.1d: costs needn't be paid).
#[test]
fn rule_508_1d_attack_with_at_least_one_only_if_able_and_free() {
    let own = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB])
        .permanent(P0, trove())
        .build();
    assert!(
        declare(&own, &[], Payment::default()).is_ok(),
        "its controller"
    );
    let tapped = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield_tapped(P0, &[BEAR_CUB])
        .permanent(P1, trove())
        .build();
    assert!(
        declare(&tapped, &[], Payment::default()).is_ok(),
        "none able"
    );
    let taxed = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB, FOREST, FOREST])
        .battlefield(P1, &[PROPAGANDA])
        .permanent(P1, trove())
        .build();
    assert!(
        declare(&taxed, &[], Payment::default()).is_ok(),
        "only for a cost"
    );
}

/// Rules 508.1d / 508.1h / 113.1b / 611.2a (Forbidding Spirit): "until your
/// next turn, creatures can't attack you or planeswalkers you control
/// unless their controller pays {2} for each of those creatures", given to
/// a player by a resolved effect: the opponent pays {2} per attacker on
/// their turn, needn't attack, and pays nothing once the next turn of the
/// effect's controller has begun.
#[test]
fn rule_508_1h_a_cost_to_attack_given_to_a_player_until_their_next_turn() {
    let spirit = CardDefinition::creature(
        OracleId::new("test-forbidding"),
        "Test Forbidding",
        "{0}",
        &["Spirit"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::UntilYourNextTurn(Box::new(Effect::player_gets(PlayerRef::Controller, StaticAbility::cost_to_attack(
ObjectFilter::creature(),
Who::You,
ManaCost::parse("{2}").unwrap(),
)
.or_planeswalkers()))),
        )
        .with_text("When this creature enters, until your next turn, creatures can't attack you or planeswalkers you control unless their controller pays {2} for each of those creatures."),
    );
    let s = Scenario::new()
        .card_in_hand(P0, spirit)
        .battlefield(P1, &[BEAR_CUB, FOREST, FOREST])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let card = s.find_in_hand_named(P0, "Test Forbidding").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&s);
    let at_p1s_attack = |s: &GameState| {
        advance_until(s, |s| {
            s.turn.active_player == P1
                && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        })
    };
    let s = at_p1s_attack(&s);
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let forests = s.find_all_on_battlefield(P1, &FOREST);
    let declare_p1 = |s: &GameState, attackers: &[ObjectId], payment: Payment| {
        apply(
            s,
            GameAction::declare_attackers(
                P1,
                attackers
                    .iter()
                    .map(|a| AttackDeclaration {
                        attacker: *a,
                        target: AttackTarget::Player(P0),
                    })
                    .collect(),
            )
            .payment(payment)
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(
        declare_p1(&s, &[bear], Payment::default()).is_err(),
        "{{2}} to attack"
    );
    assert!(declare_p1(&s, &[bear], Payment::tap(&forests)).is_ok());
    assert!(declare_p1(&s, &[], Payment::default()).is_ok());
    // P0's next turn ends the effect: on P1's following turn it's free.
    let s = declare_p1(&s, &[], Payment::default()).unwrap();
    let s = advance_until(&s, |s| s.turn.active_player == P0);
    let s = at_p1s_attack(&s);
    assert!(declare_p1(&s, &[bear], Payment::default()).is_ok());
}

/// Rules 508.1d / 508.1h / 107.3c: "creatures can't attack you or
/// planeswalkers you control unless their controller pays {X} for each of
/// those creatures, where X is the number of enchantments you control":
/// X counted for the defending player as attackers are declared, per
/// attacker; a creature that attacks if able needn't (Sphere of Safety's
/// ruling).
#[test]
fn rule_508_1h_a_cost_to_attack_scaled_by_an_amount() {
    let sphere = CardDefinition::enchantment(OracleId::new("test-sphere"), "Test Sphere", "{0}")
        .with_ability(Ability::Static(
            StaticAbility::cost_to_attack(
                ObjectFilter::creature(),
                Who::You,
                ManaCost::parse("{X}").unwrap(),
            )
            .or_planeswalkers()
            .with_x_is(Amount::Aggregate {
                over: Objects::Matching(
                    ObjectFilter::permanent()
                        .with_type(CardType::Enchantment)
                        .you_control(),
                ),
                what: Aggregate::Count,
            }),
        ));
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB, JUGGERNAUT])
        .battlefield(P1, &[GLORIOUS_ANTHEM])
        .permanent(P1, sphere)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(
        declare(&s, &[], Payment::default()).is_ok(),
        "Juggernaut needn't pay"
    );
    assert!(declare(&s, &[bears], Payment::from_pool()).is_ok());
    let s = declare(&s, &[bears, cub], Payment::from_pool()).unwrap();
    assert_eq!(
        s.player(P0).mana_pool.total(),
        0,
        "{{2}} for each of two attackers"
    );
}

#[test]
fn a_creature_that_must_attack_needn_t_pay_to_attack() {
    // Rule 508.1d: Juggernaut attacks each combat if able, but its
    // controller isn't required to pay Propaganda's cost.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[JUGGERNAUT, FOREST, FOREST])
        .battlefield(P1, &[PROPAGANDA])
        .build();
    assert!(declare(&s, &[], Payment::default()).is_ok());
    let without = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[JUGGERNAUT])
        .build();
    assert!(declare(&without, &[], Payment::default()).is_err());
}

#[test]
fn soaring_lightbringer_triggers_once_per_player_attacked() {
    // Rule 508.3e: "whenever you attack a player"; its token enters
    // attacking that player (508.4, specified by the effect).
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SOARING_LIGHTBRINGER, BEAR_CUB, BEAR_CUB])
        .build();
    let bears = s.find_all_on_battlefield(P0, &BEAR_CUB);
    let s = declare(&s, &bears, Payment::default()).unwrap();
    assert_eq!(s.stack.len(), 1, "one player attacked, one trigger");
    let s = resolve_top(&s);
    let glimmer = s.find_on_battlefield_named(P0, "Glimmer Token").unwrap();
    let o = s.object(glimmer).unwrap();
    assert_eq!(o.attacking, Some(AttackTarget::Player(P1)));
    assert!(o.tapped);
    assert!(
        s.has_keyword(glimmer, Keyword::Flying),
        "an enchantment creature"
    );
    assert!(
        !s.has_keyword(bears[0], Keyword::Flying),
        "a creature that isn't an enchantment doesn't fly"
    );
}

#[test]
fn yuriko_double_strike_when_attacking_a_player_alone_and_no_spells_in_combat() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .mana(P0, ManaType::Red, 1)
        .battlefield(P0, &[YURIKO_BLADE_OF_THE_MIGHTY, BEAR_CUB, BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let bears = s.find_all_on_battlefield(P0, &BEAR_CUB);
    // Rule 506.6: the only creature attacking that player.
    let alone = resolve_top(&declare(&s, &bears[..1], Payment::default()).unwrap());
    assert!(alone.has_keyword(bears[0], Keyword::DoubleStrike));
    let two = declare(&s, &bears, Payment::default()).unwrap();
    assert!(two.stack.is_empty());
    // During combat, no spells.
    assert!(
        try_cast(
            &alone,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
}

#[test]
fn archangel_of_tithes_taxes_attacks_on_planeswalkers_and_blocks() {
    // Rule 508.1h: attacking P1's planeswalker costs {1} while the
    // Archangel is untapped.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB, FOREST])
        .battlefield(P1, &[ARCHANGEL_OF_TITHES, AJANI_CALLER_OF_THE_PRIDE])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let ajani = s
        .find_on_battlefield(P1, &AJANI_CALLER_OF_THE_PRIDE)
        .unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let at_ajani = |payment: Payment| {
        apply(
            &s,
            GameAction::declare_attackers(
                P0,
                vec![AttackDeclaration {
                    attacker: bear,
                    target: AttackTarget::Planeswalker(ajani),
                }],
            )
            .payment(payment)
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(at_ajani(Payment::default()).is_err());
    assert!(at_ajani(Payment::tap(&[forest])).is_ok());
}

#[test]
fn archangel_of_tithes_attacking_makes_blocking_cost_one() {
    // Rules 509.1d-f: P1 pays {1} per blocker, in full, or can't block.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ARCHANGEL_OF_TITHES])
        .battlefield(P1, &[SKYRAKER_GIANT, FOREST])
        .build();
    let angel = s.find_on_battlefield(P0, &ARCHANGEL_OF_TITHES).unwrap();
    let s = attack(&s, P0, &[angel], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let giant = s.find_on_battlefield(P1, &SKYRAKER_GIANT).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let blocks = |payment: Payment| {
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: giant,
                    attacker: angel,
                }],
            )
            .payment(payment)
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(blocks(Payment::default()).is_err(), "unpaid");
    let s = blocks(Payment::tap(&[forest])).unwrap();
    assert_eq!(s.object(giant).unwrap().blocking, vec![angel]);
    assert!(s.object(forest).unwrap().tapped);
}

/// Rule 508.7: Portal Mage reselects what an attacking creature attacks:
/// the defending player moves the attack from their planeswalker to
/// themselves. 508.7a: it's still attacking (and didn't attack again);
/// 508.7c: only an opponent of its controller or their planeswalkers.
#[test]
fn portal_mage_reselects_what_a_creature_attacks() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[AJANI_CALLER_OF_THE_PRIDE])
        .hand(P1, &[PORTAL_MAGE])
        .mana(P1, ManaType::Blue, 3)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let ajani = s
        .find_on_battlefield(P1, &AJANI_CALLER_OF_THE_PRIDE)
        .unwrap();
    let s = apply(
        &s,
        GameAction::declare_attackers(
            P0,
            vec![AttackDeclaration {
                attacker: bear,
                target: AttackTarget::Planeswalker(ajani),
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    let s = resolve_top(&cast(&s, P1, &PORTAL_MAGE, vec![], Payment::from_pool()));
    let s = choose_targets(&s, P1, vec![Target::Object(bear)]);
    let s = resolve_top(&s);
    let Some(Decision::EffectChoice {
        player,
        choice: EffectChoice::AttackTarget { options, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected a choice, got {:?}", s.pending);
    };
    assert_eq!(player, P1);
    assert_eq!(options.len(), 2, "P1 or Ajani, never P0");
    let to_p1 = options
        .iter()
        .position(|o| *o == AttackTarget::Player(P1))
        .unwrap();
    let s = option(&s, P1, to_p1);
    assert_eq!(
        s.object(bear).unwrap().attacking,
        Some(AttackTarget::Player(P1))
    );
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 18);
}

fn test_creature(name: &str, keywords: &[Keyword]) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new(format!("test-{name}")),
        name,
        "{0}",
        &["Test"],
        2,
        2,
    )
    .with_keywords(keywords)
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

/// Rule 508.1c: "this creature can't attack unless you control another
/// artifact" (a "can't attack" restriction that applies while the
/// condition doesn't hold).
#[test]
fn a_creature_that_cant_attack_unless_you_control_another_artifact() {
    let another_artifact = Condition::AmountAtLeast {
        amount: Amount::Aggregate {
            over: Objects::Matching(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .you_control()
                    .other(),
            ),
            what: Aggregate::Count,
        },
        n: 1,
    };
    let mouser = test_creature("Mouser", &[])
        .also_type(CardType::Artifact)
        .with_ability(Ability::as_long_as(
            Condition::Not(Box::new(another_artifact)),
            StaticAbility::Restriction {
                filter: ObjectFilter::attached_self(),
                restriction: Restriction::CantAttack,
            },
        ));
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, mouser.clone())
        .build();
    let id = s.find_on_battlefield_named(P0, "Mouser").unwrap();
    assert!(matches!(
        attack_with(&s, P0, &[(id, P1)]),
        Err(InvalidAction::IllegalAttacker { .. })
    ));
    let trinket = CardDefinition::artifact(OracleId::new("test-trinket"), "Trinket", "{0}");
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, mouser)
        .permanent(P0, trinket)
        .build();
    let id = s.find_on_battlefield_named(P0, "Mouser").unwrap();
    assert!(attack_with(&s, P0, &[(id, P1)]).is_ok());
}

/// Rule 508.1c: "creatures with flying can't attack you"; a creature that
/// attacks each combat if able but can't attack anything isn't required to
/// (508.1d).
#[test]
fn flying_creatures_cant_attack_you() {
    let storm = CardDefinition::enchantment(OracleId::new("test-storm"), "Test Storm", "{0}")
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::creature().with_keyword(Keyword::Flying),
            restriction: Restriction::cant_attack_player(Who::You),
        }));
    let eager = test_creature("Eager Bird", &[Keyword::Flying]).with_ability(Ability::Static(
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::AttacksEachCombatIfAble,
        },
    ));
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, eager)
        .battlefield(P0, &[BEAR_CUB])
        .permanent(P1, storm)
        .build();
    let bird = s.find_on_battlefield_named(P0, "Eager Bird").unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(matches!(
        attack_with(&s, P0, &[(bird, P1)]),
        Err(InvalidAction::IllegalAttacker { .. })
    ));
    assert!(attack_with(&s, P0, &[]).is_ok());
    assert!(attack_with(&s, P0, &[(bear, P1)]).is_ok());
}

/// Rules 508.1d / 611.2a / 113.1b: "until your next turn, each creature
/// attacks each combat if able and attacks a player other than you if
/// able" (Maximum Carnage's chapter I): requirements on every creature,
/// including ones that weren't there as it resolved, until its
/// controller's next turn begins.
#[test]
fn until_your_next_turn_each_creature_attacks_a_player_other_than_you_if_able() {
    let carnage = CardDefinition::instant(OracleId::new("test-carnage"), "Test Carnage", "{0}")
        .spell(
            vec![],
            Effect::UntilYourNextTurn(Box::new(Effect::grant_player_abilities(vec![
                Ability::Static(StaticAbility::Restriction {
                    filter: ObjectFilter::creature(),
                    restriction: Restriction::AttacksEachCombatIfAble,
                }),
                Ability::Static(StaticAbility::Restriction {
                    filter: ObjectFilter::creature(),
                    restriction: Restriction::AttacksPlayerIfAble(Who::Opponent),
                }),
            ]))),
        );
    // Three players; it's P1's turn, and P0 casts it.
    let s = Scenario::new()
        .players(3)
        .active_player(P1)
        .step(Step::PrecombatMain)
        .card_in_hand(P0, carnage)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .unknown_library(PlayerId(2), 5)
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let s = apply(&s, GameAction::pass(PlayerId(2)), &ApplyFlags::NONE).unwrap();
    let card = s.find_in_hand_named(P0, "Test Carnage").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(attack_with(&s, P1, &[]).is_err(), "it attacks if able");
    assert!(
        attack_with(&s, P1, &[(bear, P0)]).is_err(),
        "it attacks a player other than P0 if able"
    );
    let s = attack_with(&s, P1, &[(bear, PlayerId(2))]).unwrap();
    // It lasts until P0's next turn begins.
    let s = advance_until(&s, |s| {
        s.turn.active_player == PlayerId(2) && s.turn.step == Step::PrecombatMain
    });
    assert_eq!(s.command.len(), 1);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain
    });
    assert!(s.command.is_empty());
}

/// "Whenever a creature you control enters attacking, you gain 1 life."
fn enters_attacking_watcher() -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("test-watcher"), "Test Watcher", "{0}").with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::creature().you_control().attacking()),
            vec![],
            Effect::gain_life(1),
        )
        .with_text("Whenever a creature you control enters attacking, you gain 1 life."),
    )
}

/// An instant whose effect is `put`, then "tapped and attacking".
fn tapped_and_attacking(put: Effect) -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-charge"), "Test Charge", "{0}").spell(
        vec![],
        Effect::seq(vec![
            put.named("entered"),
            Effect::PutIntoCombatAttacking(Objects::named("entered")),
        ]),
    )
}

/// P0 attacking P1 with a Bear Cub, holding `charge` and Grizzly Bears,
/// with priority in the declare attackers step; P1 controls `p1`.
fn attacking_with_charge(charge: CardDefinition, p1: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB])
        .permanent(P0, enters_attacking_watcher())
        .battlefield(P1, p1)
        .card_in_hand(P0, charge)
        .hand(P0, &[GRIZZLY_BEARS])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    declare(&s, &[bear], Payment::default()).unwrap()
}

fn soldier_token() -> CardDefinition {
    CardDefinition::creature_token("Soldier", &[Color::White], &["Soldier"], 1, 1)
}

/// Rules 508.4 / 603.6a: a creature token created "tapped and attacking"
/// enters attacking: it is attacking as the event that puts it onto the
/// battlefield happens, so "whenever a creature enters attacking" sees it.
#[test]
fn a_token_created_tapped_and_attacking_enters_attacking() {
    let s = attacking_with_charge(
        tapped_and_attacking(Effect::create_tokens(soldier_token(), 1).tapped()),
        &[],
    );
    let charge = s.find_in_hand_named(P0, "Test Charge").unwrap();
    let s = resolve_top(&cast_from(&s, P0, charge, vec![], Payment::from_pool()).unwrap());
    let token = s
        .permanents()
        .find(|o| o.card.name == "Soldier Token")
        .unwrap();
    assert!(token.tapped);
    assert_eq!(token.attacking, Some(AttackTarget::Player(P1)));
    assert_eq!(s.stack.len(), 1, "the enters-attacking trigger");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 21);
}

/// Rules 508.4 / 603.6a: a card put onto the battlefield from a hand
/// tapped and attacking enters attacking too.
#[test]
fn a_card_put_onto_the_battlefield_tapped_and_attacking_enters_attacking() {
    let s = attacking_with_charge(
        tapped_and_attacking(Effect::PutOntoBattlefield {
            what: Objects::Matching(
                ObjectFilter::card_in_hand()
                    .you_own()
                    .named("Grizzly Bears"),
            ),
            owner_controls: false,
            tapped: true,
            counters: vec![],
            under: None,
            attached_to: None,
        }),
        &[],
    );
    let charge = s.find_in_hand_named(P0, "Test Charge").unwrap();
    let s = resolve_top(&cast_from(&s, P0, charge, vec![], Payment::from_pool()).unwrap());
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(
        s.object(bears).unwrap().attacking,
        Some(AttackTarget::Player(P1))
    );
    assert_eq!(s.stack.len(), 1, "the enters-attacking trigger");
}

/// Rule 508.4: with a planeswalker to attack too, the controller chooses
/// what the entering creature attacks; it entered attacking either way
/// (603.6a: the trigger saw it), and the choice is made before anything
/// is put on the stack.
#[test]
fn a_creature_entering_attacking_with_a_choice_of_what_to_attack() {
    let s = attacking_with_charge(
        tapped_and_attacking(Effect::create_tokens(soldier_token(), 1).tapped()),
        &[AJANI_CALLER_OF_THE_PRIDE],
    );
    let ajani = s
        .find_on_battlefield(P1, &AJANI_CALLER_OF_THE_PRIDE)
        .unwrap();
    let charge = s.find_in_hand_named(P0, "Test Charge").unwrap();
    let s = resolve_top(&cast_from(&s, P0, charge, vec![], Payment::from_pool()).unwrap());
    let Some(Decision::EffectChoice {
        player,
        choice: EffectChoice::AttackTarget { options, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected a choice, got {:?}", s.pending);
    };
    assert_eq!(player, P0);
    let at_ajani = options
        .iter()
        .position(|o| *o == AttackTarget::Planeswalker(ajani))
        .unwrap();
    let s = option(&s, P0, at_ajani);
    let token = s
        .permanents()
        .find(|o| o.card.name == "Soldier Token")
        .unwrap();
    assert_eq!(token.attacking, Some(AttackTarget::Planeswalker(ajani)));
    assert_eq!(s.stack.len(), 1, "the enters-attacking trigger");
}

/// Rule 506.3b: a creature put onto the battlefield attacking under the
/// control of a player who isn't attacking enters, but isn't attacking.
#[test]
fn a_creature_entering_attacking_under_a_non_attacking_player_isnt_attacking() {
    let gift = CardDefinition::instant(OracleId::new("test-gift"), "Test Gift", "{0}").spell(
        vec![],
        Effect::seq(vec![
            Effect::create_tokens_for(PlayerRef::EachOpponent, soldier_token(), Amount::Fixed(1))
                .tapped()
                .named("created"),
            Effect::PutIntoCombatAttacking(Objects::named("created")),
        ]),
    );
    let s = attacking_with_charge(gift, &[]);
    let gift = s.find_in_hand_named(P0, "Test Gift").unwrap();
    let s = resolve_top(&cast_from(&s, P0, gift, vec![], Payment::from_pool()).unwrap());
    let token = s
        .permanents()
        .find(|o| o.card.name == "Soldier Token")
        .unwrap();
    assert_eq!(token.controller, P1);
    assert!(token.tapped);
    assert_eq!(token.attacking, None);
}

/// "If a creature you control would enter while you control an attacking
/// creature, instead it enters tapped and attacking."
fn tapped_and_attacking_while_attacking() -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("test-firebrand"), "Test Firebrand", "{0}")
        .with_ability(Ability::as_long_as(
            Condition::AmountAtLeast {
                amount: Amount::Aggregate {
                    over: Objects::Matching(ObjectFilter::creature().you_control().attacking()),
                    what: Aggregate::Count,
                },
                n: 1,
            },
            StaticAbility::EntersTappedAndAttacking {
                filter: ObjectFilter::creature().you_control(),
            },
        ))
}

/// An instant putting Grizzly Bears from your hand onto the battlefield
/// (not attacking).
fn put_bears() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-put"), "Test Put", "{0}").spell(
        vec![],
        Effect::PutOntoBattlefield {
            what: Objects::Matching(
                ObjectFilter::card_in_hand()
                    .you_own()
                    .named("Grizzly Bears"),
            ),
            owner_controls: false,
            tapped: false,
            counters: vec![],
            under: None,
            attached_to: None,
        },
    )
}

/// P0 attacking P1 with a Bear Cub under a "creatures you control enter
/// tapped and attacking" effect, holding Test Put and Grizzly Bears; P1
/// controls `p1`.
fn attacking_with_firebrand(p1: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB])
        .permanent(P0, enters_attacking_watcher())
        .permanent(P0, tapped_and_attacking_while_attacking())
        .battlefield(P1, p1)
        .card_in_hand(P0, put_bears())
        .hand(P0, &[GRIZZLY_BEARS])
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    declare(&s, &[cub], Payment::default()).unwrap()
}

/// Rules 508.4 / 614.1c: "creatures you control enter tapped and
/// attacking" replaces how the creature enters: it's tapped and attacking
/// (the only thing it can attack, in a two-player game with no
/// planeswalker or battle) as it enters, so "whenever a creature enters
/// attacking" sees it (603.6a).
#[test]
fn rule_508_4_a_replacement_has_a_creature_enter_tapped_and_attacking() {
    let s = attacking_with_firebrand(&[]);
    let put = s.find_in_hand_named(P0, "Test Put").unwrap();
    let s = resolve_top(&cast_from(&s, P0, put, vec![], Payment::from_pool()).unwrap());
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let o = s.object(bears).unwrap();
    assert!(o.tapped, "enters tapped");
    assert_eq!(o.attacking, Some(AttackTarget::Player(P1)));
    assert_eq!(s.stack.len(), 1, "the enters-attacking trigger");
}

/// Rule 508.4: with a planeswalker to attack too, the controller chooses
/// what it attacks as it enters (an "as this enters" choice, 614.12a).
#[test]
fn rule_508_4_choosing_what_a_creature_entering_attacking_attacks() {
    let s = attacking_with_firebrand(&[AJANI_CALLER_OF_THE_PRIDE]);
    let ajani = s
        .find_on_battlefield(P1, &AJANI_CALLER_OF_THE_PRIDE)
        .unwrap();
    let put = s.find_in_hand_named(P0, "Test Put").unwrap();
    let s = resolve_top(&cast_from(&s, P0, put, vec![], Payment::from_pool()).unwrap());
    let Some(Decision::EnterChoice {
        player,
        kind: EnterChoiceKind::AttackTarget,
        ..
    }) = s.pending.clone()
    else {
        panic!("expected the choice, got {:?}", s.pending);
    };
    assert_eq!(player, P0);
    let labels = queries::choice_labels(&s);
    let at_ajani = labels
        .iter()
        .position(|l| l.contains("Ajani"))
        .expect("Ajani is an option");
    let s = option(&s, P0, at_ajani);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let o = s.object(bears).unwrap();
    assert!(o.tapped);
    assert_eq!(o.attacking, Some(AttackTarget::Planeswalker(ajani)));
    assert_eq!(s.stack.len(), 1, "the enters-attacking trigger");
}

/// Rule 614.12: the replacement applies only while its condition holds as
/// the creature would enter: with no attacking creature, it enters as
/// usual.
#[test]
fn rule_508_4_no_attacking_creature_no_entering_attacking() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .permanent(P0, tapped_and_attacking_while_attacking())
        .card_in_hand(P0, put_bears())
        .hand(P0, &[GRIZZLY_BEARS])
        .build();
    let put = s.find_in_hand_named(P0, "Test Put").unwrap();
    let s = resolve_top(&cast_from(&s, P0, put, vec![], Payment::from_pool()).unwrap());
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let o = s.object(bears).unwrap();
    assert!(!o.tapped);
    assert_eq!(o.attacking, None);
}

/// Rules 508.1f / 701.26a: "whenever a creature an opponent controls
/// becomes tapped, if it isn't being declared as an attacker": tapping it
/// with an effect triggers; tapping it by attacking doesn't.
#[test]
fn rule_508_1f_becoming_tapped_by_being_declared_an_attacker() {
    let circle = || {
        CardDefinition::enchantment(OracleId::new("test-circle"), "Test Circle", "{0}")
            .with_ability(
                Ability::triggered(
                    Trigger::On(
                        EventFilter::new(EventKind::Tapped)
                            .object(ObjectFilter::creature().opponent_controls())
                            .without(EventPredicate::TappedAttacking),
                    ),
                    vec![],
                    Effect::gain_life(1),
                )
                .with_text("Whenever a creature an opponent controls becomes tapped, if it isn't being declared as an attacker, you gain 1 life."),
            )
    };
    let tap = CardDefinition::instant(OracleId::new("test-tap"), "Test Tap", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::Tap(Objects::Target(0)),
    );
    let s = Scenario::new()
        .active_player(P1)
        .permanent(P0, circle())
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P1, &[bears], P0);
    assert!(s.object(bears).unwrap().tapped);
    assert!(s.stack.is_empty(), "attacking doesn't trigger it");
    // Tapped by a spell: it triggers.
    let s = Scenario::new()
        .permanent(P0, circle())
        .card_in_hand(P0, tap)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let card = s.find_in_hand_named(P0, "Test Tap").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(s.stack.len(), 1, "tapped by a spell");
    assert_eq!(resolve_top(&s).player(P0).life, 21);
}

/// Rules 508.1h / 107.4f: a cost to attack with Phyrexian mana ("unless
/// their controller pays {W/P} for each of those creatures", Norn's
/// Annex) may be paid with 2 life per Phyrexian symbol, named in the
/// declaration's payment like a spell's.
#[test]
fn rule_508_1h_phyrexian_mana_in_a_cost_to_attack_paid_with_life() {
    let annex = CardDefinition::artifact(OracleId::new("test-annex"), "Test Annex", "{0}")
        .with_ability(Ability::Static(
            StaticAbility::cost_to_attack(
                ObjectFilter::creature(),
                Who::You,
                ManaCost::parse("{W/P}").unwrap(),
            )
            .or_planeswalkers(),
        ));
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .permanent(P1, annex)
        .mana(P0, ManaType::White, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let life = |n| Payment {
        phyrexian_life: n,
        ..Payment::from_pool()
    };
    // One with {W}, one with 2 life.
    let s2 = declare(&s, &[bears, cub], life(1)).unwrap();
    assert_eq!(s2.player(P0).life, 18);
    assert_eq!(s2.player(P0).mana_pool.total(), 0);
    // Both with life, the {W} left floating.
    let s3 = declare(&s, &[bears, cub], life(2)).unwrap();
    assert_eq!(s3.player(P0).life, 16);
    assert_eq!(s3.player(P0).mana_pool.total(), 1);
    // Not more symbols than the cost has.
    assert!(declare(&s, &[bears, cub], life(3)).is_err());
    // Auto-payment spends the {W}, then life for the rest.
    let action = GameAction::declare_attackers(
        P0,
        [bears, cub]
            .iter()
            .map(|a| AttackDeclaration {
                attacker: *a,
                target: AttackTarget::Player(P1),
            })
            .collect(),
    )
    .build();
    let paid = mtg_engine::queries::auto_payment(&s, &action).unwrap();
    let s4 = apply(&s, paid, &ApplyFlags::NONE).unwrap();
    assert_eq!(s4.player(P0).life, 18);
}

/// "You choose which creatures attack this turn."
fn attack_commander() -> CardDefinition {
    CardDefinition::artifact(
        OracleId::new("t-attack-commander"),
        "Attack Commander",
        "{0}",
    )
    .with_ability(Ability::activated(
        vec![Cost::Mana(ManaCost::parse("{0}").unwrap())],
        vec![],
        Effect::this_turn_only(StaticAbility::ChoosesOpponentsAttackers),
    ))
}

/// P1 commands P0's attackers, with P0's `creatures` on the battlefield:
/// the state where P1 chooses, and the creatures.
fn commanded_attack(setup: Scenario, creatures: Vec<CardDefinition>) -> (GameState, Vec<ObjectId>) {
    let names: Vec<String> = creatures.iter().map(|c| c.name.clone()).collect();
    let mut setup = setup.permanent(P1, attack_commander());
    for c in creatures {
        setup = setup.permanent(P0, c);
    }
    let s = setup.build();
    let ids: Vec<ObjectId> = names
        .iter()
        .map(|n| s.find_on_battlefield_named(P0, n).unwrap())
        .collect();
    let commander = s.find_on_battlefield_named(P1, "Attack Commander").unwrap();
    let s = act(&s, GameAction::PassPriority { player: P0 });
    let s = resolve_top(&activate(&s, P1, commander, 0, vec![], Payment::from_pool()).unwrap());
    let s = advance_until(&s, |s| s.turn.step == Step::DeclareAttackers);
    (s, ids)
}

fn commanded(name: &str) -> CardDefinition {
    CardDefinition::creature(OracleId::new(name), name, "{G}", &["Bear"], 2, 2)
}

/// Rule 508.1a: another player chooses which creatures attack; the active
/// player declares exactly those (queries offer no others).
#[test]
fn rule_508_1a_an_opponent_chooses_the_attackers() {
    let (s, ids) = commanded_attack(Scenario::new(), vec![commanded("One"), commanded("Two")]);
    assert!(
        matches!(&s.pending, Some(Decision::ChooseAttackers { player: P1, candidates, .. })
        if *candidates == ids)
    );
    let s = choose(&s, P1, vec![ids[1]]);
    let options = queries::attack_options(&s, P0);
    assert_eq!(options.len(), 1);
    for wrong in [vec![], vec![ids[0]], ids.clone()] {
        let attackers = wrong
            .iter()
            .map(|id| AttackDeclaration {
                attacker: *id,
                target: AttackTarget::Player(P1),
            })
            .collect();
        let wrong = GameAction::declare_attackers(P0, attackers).build();
        assert!(apply(&s, wrong, &ApplyFlags::NONE).is_err());
    }
    let s = attack(&s, P0, &[ids[1]], P1);
    assert!(s.object(ids[1]).unwrap().is_attacking());
    assert!(s.turn.attackers_chosen.is_none());
}

/// Rule 508.1a: choosing none declares no attack.
#[test]
fn rule_508_1a_an_opponent_chooses_no_attackers() {
    let (s, _) = commanded_attack(Scenario::new(), vec![commanded("One")]);
    let s = choose(&s, P1, vec![]);
    assert!(!matches!(
        s.pending,
        Some(Decision::DeclareAttackers { .. })
    ));
    assert!(s.permanents().all(|o| !o.is_attacking()));
}

/// Rules 508.1c-d: the choice obeys restrictions and requirements.
#[test]
fn rule_508_1d_the_chosen_attackers_obey_requirements() {
    let must = commanded("Must").with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::AttacksEachCombatIfAble,
    }));
    let (s, ids) = commanded_attack(Scenario::new(), vec![must, commanded("Other")]);
    let choice = |objects| {
        let action = GameAction::ChooseObjects {
            player: P1,
            objects,
        };
        apply(&s, action, &ApplyFlags::NONE)
    };
    assert!(choice(vec![ids[1]]).is_err());
    assert!(choice(vec![]).is_err());
    assert!(choice(vec![ids[0], ids[0]]).is_err());
    assert!(choice(ids.clone()).is_ok());
}

/// Rule 508.1h: the active player may refuse a cost to attack; the other
/// player then chooses again.
#[test]
fn rule_508_1h_a_cost_to_attack_may_be_refused() {
    let tax = CardDefinition::enchantment(OracleId::new("t-tax"), "Attack Tax", "{0}")
        .with_ability(Ability::Static(StaticAbility::cost_to_attack(
            ObjectFilter::creature(),
            Who::You,
            ManaCost::parse("{2}").unwrap(),
        )));
    let (s, ids) = commanded_attack(Scenario::new().permanent(P1, tax), vec![commanded("One")]);
    let s = choose(&s, P1, vec![ids[0]]);
    let s = act(&s, GameAction::declare_attackers(P0, vec![]).build());
    assert!(matches!(
        s.pending,
        Some(Decision::ChooseAttackers { player: P1, .. })
    ));
    let s = choose(&s, P1, vec![]);
    assert!(s.permanents().all(|o| !o.is_attacking()));
}

/// Rule 508.1f: "attacking doesn't cause creatures you control to tap".
#[test]
fn an_effect_can_keep_attackers_from_tapping() {
    let leader = |who| {
        CardDefinition::enchantment(OracleId::new("test-leader"), "Leader", "{0}").with_ability(
            Ability::Static(StaticAbility::AttackingDoesntTap {
                filter: ObjectFilter::creature().controlled_by(who),
            }),
        )
    };
    for (who, taps) in [
        (ControllerFilter::You, false),
        (ControllerFilter::Opponent, true),
    ] {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[BEAR_CUB])
            .permanent(P0, leader(who))
            .build();
        let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        let s = attack(&s, P0, &[bear], P1);
        assert_eq!(s.object(bear).unwrap().tapped, taps);
    }
}

/// Rules 508.1a / 508.1c: a creature that could have been declared as an
/// attacker and wasn't is known to have stayed home; one that couldn't
/// attack isn't.
#[test]
fn creatures_that_could_have_attacked_but_didnt_are_known() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB, BEAR_CUB])
        .permanent(
            P0,
            CardDefinition::creature(OracleId::new("test-wall"), "Wall", "{0}", &["Wall"], 0, 4)
                .with_keywords(&[Keyword::Defender]),
        )
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let bears: Vec<ObjectId> = s
        .battlefield
        .iter()
        .copied()
        .filter(|id| face_name(&s, *id) == "Bear Cub")
        .collect();
    let s = attack(&s, P0, &bears[..1], P1);
    let stayed: Vec<ObjectId> = s
        .history
        .this_turn
        .iter()
        .filter_map(|e| match e {
            GameEvent::DidntAttack { object } => Some(*object),
            _ => None,
        })
        .collect();
    assert_eq!(stayed, [bears[1]], "not the wall, nor another player's");
}

/// Rules 508.1d / 508.1h: "creatures can't attack planeswalkers you control
/// unless their controller pays {1} for each creature they control that's
/// attacking a planeswalker you control": attacking the player is free, and
/// only the creatures attacking a planeswalker are paid for.
#[test]
fn rule_508_1h_a_cost_to_attack_planeswalkers_only() {
    let keeper = CardDefinition::enchantment(OracleId::new("test-keeper"), "Test Keeper", "{0}")
        .with_ability(Ability::Static(
            StaticAbility::cost_to_attack(
                ObjectFilter::creature(),
                Who::You,
                ManaCost::parse("{1}").unwrap(),
            )
            .only_planeswalkers(),
        ));
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .permanent(P1, test_jace())
        .permanent(P1, keeper)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let jace = s.find_on_battlefield_named(P1, "Test Jace").unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let (player, walker) = (AttackTarget::Player(P1), AttackTarget::Planeswalker(jace));
    // The pool holds {1}: attacking for more, or without it, is refused.
    let mut broke = s.clone();
    broke.player_mut(P0).mana_pool.clear();
    let declare = |s: &GameState, attacks: &[(ObjectId, AttackTarget)]| {
        let attackers = attacks
            .iter()
            .map(|(attacker, target)| AttackDeclaration {
                attacker: *attacker,
                target: *target,
            })
            .collect();
        let action = GameAction::declare_attackers(P0, attackers).payment(Payment::from_pool());
        apply(s, action.build(), &ApplyFlags::NONE)
    };
    assert!(declare(&broke, &[(bears, player), (cub, player)]).is_ok());
    assert!(declare(&broke, &[(bears, walker)]).is_err());
    let paid = declare(&s, &[(bears, walker), (cub, player)]).unwrap();
    assert_eq!(paid.player(P0).mana_pool.total(), 0, "{{1}} for the one");
    assert!(declare(&s, &[(bears, walker), (cub, walker)]).is_err());
}

/// Rule 508.1d: "attacks this turn if able" and "attacks you this turn if
/// able" ask for one attack from when the effect begins: a creature that has
/// made it may stay home in an additional combat phase, and one that attacked
/// before must attack again.
#[test]
fn rule_508_1d_attacks_this_turn_if_able_once() {
    for restriction in [
        Restriction::attacks_this_turn_if_able(),
        Restriction::attacks_player_this_turn_if_able(Who::Opponent),
    ] {
        let taunt = CardDefinition::instant(OracleId::new("test-goad"), "Test Goad", "{0}").spell(
            vec![],
            Effect::restrict(
                Objects::Matching(ObjectFilter::creature().you_control()),
                restriction,
            ),
        );
        let more = CardDefinition::instant(OracleId::new("test-more"), "Test More", "{0}").spell(
            vec![],
            Effect::seq(vec![
                Effect::Untap(Objects::Matching(ObjectFilter::creature())),
                Effect::additional_combat_and_main_phase(),
            ]),
        );
        let start = |step| {
            let s = Scenario::new()
                .step(step)
                .battlefield(P0, &[BEAR_CUB])
                .card_in_hand(P0, taunt.clone())
                .card_in_hand(P0, more.clone())
                .build();
            let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
            (s, bear)
        };
        let play = |s: &GameState, name: &str| {
            let card = s.find_in_hand_named(P0, name).unwrap();
            resolve_top(&cast_from(s, P0, card, vec![], Payment::from_pool()).unwrap())
        };
        let declaring = |s: &GameState| {
            advance_until(s, |s| {
                matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
            })
        };
        let second_main = |s: &GameState| advance_until(s, |s| s.turn.step == Step::PostcombatMain);
        // Before combat: the first combat phase only.
        let (s, bear) = start(Step::PrecombatMain);
        let s = declaring(&play(&s, "Test Goad"));
        assert!(attack_with(&s, P0, &[]).is_err());
        let s = attack_with(&s, P0, &[(bear, P1)]).unwrap();
        let s = declaring(&play(&second_main(&s), "Test More"));
        assert!(attack_with(&s, P0, &[]).is_ok());
        // After it attacked: it attacks once more.
        let (s, bear) = start(Step::PrecombatMain);
        let s = attack_with(&declaring(&s), P0, &[(bear, P1)]).unwrap();
        let s = play(&play(&second_main(&s), "Test Goad"), "Test More");
        assert!(attack_with(&declaring(&s), P0, &[]).is_err());
    }
}

/// "Whenever an opponent attacks with one or more creatures, if this
/// creature is tapped, you may have that opponent gain control of it until
/// end of combat. If you do, choose a player or planeswalker that opponent
/// is attacking. It's attacking that player or planeswalker."
fn defector() -> CardDefinition {
    CardDefinition::creature(OracleId::new("test-defector"), "Defector", "", &[], 5, 5)
        .with_keywords(&[Keyword::Defender])
        .with_ability(Ability::triggered_if(
            Trigger::attack(Who::Opponent, 1),
            Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::attached_self().tapped(true),
            },
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::UntilEndOfCombat(Box::new(Effect::GainControl {
                        what: Objects::This,
                        player: PlayerRef::ActivePlayer,
                        until_end_of_turn: true,
                    })),
                    Effect::PutIntoCombatAttackingSameAsOneOf {
                        what: Objects::This,
                        attackers: Objects::Matching(ObjectFilter::creature().attacking()),
                    },
                ])),
            },
        ))
}

/// P1 attacks with two creatures, at `targets`, while P0's Defector is
/// tapped; its trigger has resolved with P0 saying yes.
fn defected(targets: impl Fn(ObjectId) -> [AttackTarget; 2]) -> GameState {
    let s = Scenario::new()
        .active_player(P1)
        .turn(2)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[AJANI_CALLER_OF_THE_PRIDE])
        .permanent(P0, defector())
        .battlefield(P1, &[BEAR_CUB, BEAR_CUB])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let ajani = s
        .find_on_battlefield(P0, &AJANI_CALLER_OF_THE_PRIDE)
        .unwrap();
    let mut s = s;
    let defector = the_defector(&s);
    s.object_mut(defector).unwrap().tapped = true;
    let bears = s.find_all_on_battlefield(P1, &BEAR_CUB);
    let attacks = bears
        .iter()
        .zip(targets(ajani))
        .map(|(attacker, target)| AttackDeclaration {
            attacker: *attacker,
            target,
        })
        .collect();
    let s = act(&s, GameAction::declare_attackers(P1, attacks).build());
    assert_eq!(s.stack.len(), 1);
    option(&resolve_top(&s), P0, 1)
}

fn the_defector(s: &GameState) -> ObjectId {
    s.permanents()
        .find(|o| o.card.name == "Defector")
        .unwrap()
        .id
}

/// Rule 508.4: an effect has a creature attack one of the players and
/// planeswalkers being attacked: with one of them, there's no choice
/// (whatever else could be attacked); defender doesn't matter (508.4c), and
/// it doesn't untap. It returns to its owner as combat ends (511.3).
#[test]
fn rule_508_4_attacking_the_only_player_an_opponent_attacks() {
    let s = defected(|_| [AttackTarget::Player(P0); 2]);
    assert!(s.pending.is_none());
    let o = s.object(the_defector(&s)).unwrap();
    assert_eq!((o.controller, o.tapped), (P1, true));
    assert_eq!(o.attacking, Some(AttackTarget::Player(P0)));
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P0).life, 20 - 9);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.object(the_defector(&s)).unwrap().controller, P0);
}

/// Rule 508.4: a planeswalker attacked but not its controller is the only
/// thing it can attack.
#[test]
fn rule_508_4_attacking_only_the_attacked_planeswalker() {
    let s = defected(|ajani| [AttackTarget::Planeswalker(ajani); 2]);
    assert!(s.pending.is_none());
    let ajani = s
        .find_on_battlefield(P0, &AJANI_CALLER_OF_THE_PRIDE)
        .unwrap();
    assert_eq!(
        s.object(the_defector(&s)).unwrap().attacking,
        Some(AttackTarget::Planeswalker(ajani))
    );
}

/// With both attacked, the effect's controller chooses, not the attacking
/// player.
#[test]
fn rule_508_4_choosing_among_what_is_attacked() {
    let s = defected(|ajani| [AttackTarget::Player(P0), AttackTarget::Planeswalker(ajani)]);
    let Some(Decision::EffectChoice {
        player,
        choice: EffectChoice::AttackTarget { options, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected a choice, got {:?}", s.pending);
    };
    assert_eq!((player, options.len()), (P0, 2));
    let s = option(&s, P0, 1);
    assert_eq!(
        s.object(the_defector(&s)).unwrap().attacking,
        Some(options[1])
    );
}

/// Rule 508.7: "reselect which player [it's] attacking" never offers a
/// planeswalker, and does nothing for a creature attacking one.
#[test]
fn rule_508_7_reselecting_only_among_players() {
    let reselect = CardDefinition::instant(OracleId::new("test-reselect"), "Test Charge", "{0}")
        .spell(
            vec![],
            Effect::ReselectAttackedPlayer(Objects::Matching(ObjectFilter::creature().attacking())),
        );
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB, BEAR_CUB])
        .battlefield(P1, &[AJANI_CALLER_OF_THE_PRIDE])
        .card_in_hand(P0, reselect)
        .build();
    let bears = s.find_all_on_battlefield(P0, &BEAR_CUB);
    let ajani = s
        .find_on_battlefield(P1, &AJANI_CALLER_OF_THE_PRIDE)
        .unwrap();
    let targets = [AttackTarget::Player(P1), AttackTarget::Planeswalker(ajani)];
    let attacks = bears
        .iter()
        .zip(targets)
        .map(|(attacker, target)| AttackDeclaration {
            attacker: *attacker,
            target,
        })
        .collect();
    let s = act(&s, GameAction::declare_attackers(P0, attacks).build());
    let charge = s.find_in_hand_named(P0, "Test Charge").unwrap();
    let s = resolve_top(&cast_from(&s, P0, charge, vec![], Payment::from_pool()).unwrap());
    assert!(s.pending.is_none());
    for (bear, target) in bears.iter().zip(targets) {
        assert_eq!(s.object(*bear).unwrap().attacking, Some(target));
    }
}

/// Rules 508.1b / 508.1d: "each opponent must attack with at least one
/// creature each combat if able" is obeyed by attacking anything, a battle
/// too; "must attack you or a planeswalker you control" isn't by a battle.
#[test]
fn a_battle_is_an_attack_with_at_least_one_creature() {
    let siege = CardDefinition::battle(OracleId::new("test-siege"), "Siege", "{0}", &["Siege"], 5);
    let must = |st: StaticAbility| {
        CardDefinition::enchantment(OracleId::new("test-lure"), "Lure", "{0}")
            .with_ability(Ability::Static(st))
    };
    for (rule, by_battle) in [
        (
            StaticAbility::must_attack_with_at_least_one_creature(Who::Opponent),
            true,
        ),
        (
            StaticAbility::must_attack_with_at_least_one(Who::Opponent, Who::You),
            false,
        ),
    ] {
        let s = Scenario::new()
            .active_player(P1)
            .step(Step::DeclareAttackers)
            .permanent(P0, must(rule))
            .permanent(P1, siege.clone())
            .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
            .build();
        let bears = bf(&s, P1, &GRIZZLY_BEARS);
        let siege = s.find_on_battlefield_named(P1, "Siege").unwrap();
        assert_eq!(s.object(siege).unwrap().protector, Some(P0));
        let at = |target| AttackDeclaration {
            attacker: bears,
            target,
        };
        let declare = |attacks: Vec<AttackDeclaration>| {
            apply(
                &s,
                GameAction::declare_attackers(P1, attacks).build(),
                &ApplyFlags::NONE,
            )
        };
        assert!(declare(vec![]).is_err());
        assert!(declare(vec![at(AttackTarget::Player(P0))]).is_ok());
        assert_eq!(
            declare(vec![at(AttackTarget::Battle(siege))]).is_ok(),
            by_battle
        );
    }
}

/// Rules 302.6 / 508.1b: "all creatures can attack your opponents and
/// planeswalkers your opponents control as though those creatures had
/// haste" lets a creature that just came under its controller's control
/// attack those alone: not a battle (310.5), and not the ability's
/// controller.
#[test]
fn attacking_some_players_as_though_with_haste() {
    let urge = || {
        CardDefinition::enchantment(OracleId::new("test-urge"), "Urge", "{0}").with_ability(
            Ability::Static(StaticAbility::AttackAsThoughHaste {
                filter: ObjectFilter::creature(),
                defending: Some(Who::Opponent),
            }),
        )
    };
    let newcomer = || {
        CardDefinition::creature(
            OracleId::new("test-newcomer"),
            "Newcomer",
            "{0}",
            &["Orc"],
            2,
            2,
        )
    };
    let siege = CardDefinition::battle(OracleId::new("test-siege"), "Siege", "{0}", &["Siege"], 3)
        .with_back_face(CardDefinition::creature(
            OracleId::new("test-siege"),
            "Defender",
            "",
            &["Soldier"],
            1,
            1,
        ));
    // For the ability's controller, and for its opponent.
    for (attacker, allowed) in [(P0, true), (P1, false)] {
        let mut position = Scenario::new()
            .active_player(attacker)
            .permanent(P0, urge())
            .permanent(attacker, siege.clone())
            .card_in_hand(attacker, newcomer());
        for p in [P0, P1] {
            position = position.permanent(p, test_jace());
        }
        let s = position.build();
        let card = s.find_in_hand_named(attacker, "Newcomer").unwrap();
        let s = resolve_top(&cast_from(&s, attacker, card, vec![], Payment::default()).unwrap());
        let newcomer = s.find_on_battlefield_named(attacker, "Newcomer").unwrap();
        let s = advance_until(&s, |s| s.turn.step == Step::DeclareAttackers);
        let targets: Vec<AttackTarget> = queries::attack_options(&s, attacker)
            .into_iter()
            .find(|o| o.attacker == newcomer)
            .map_or(vec![], |o| o.targets);
        assert_eq!(targets.len(), if allowed { 2 } else { 0 }, "{targets:?}");
        for permanent in s.permanents() {
            let id = permanent.id;
            let target = if permanent.card.has_type(CardType::Battle) {
                AttackTarget::Battle(id)
            } else if permanent.card.has_type(CardType::Planeswalker)
                && permanent.controller != attacker
            {
                AttackTarget::Planeswalker(id)
            } else {
                continue;
            };
            let declared = apply(
                &s,
                GameAction::declare_attackers(
                    attacker,
                    vec![AttackDeclaration {
                        attacker: newcomer,
                        target,
                    }],
                )
                .build(),
                &ApplyFlags::NONE,
            );
            let walker = matches!(target, AttackTarget::Planeswalker(_));
            assert_eq!(declared.is_ok(), allowed && walker, "{target:?}");
        }
        let defender = s.opponents(attacker)[0];
        let declared = try_declare_attack(&s, attacker, &[newcomer], defender);
        assert_eq!(declared.is_ok(), allowed);
    }
}

/// Rule 508.1b: "another target creature attacking the same player or
/// planeswalker as this creature": the attacker's own target, by creatures
/// attacking a player or one planeswalker; once this creature has left the
/// battlefield, as it was attacking then (608.2h).
#[test]
fn attacking_the_same_player_or_planeswalker_as_this() {
    let captain = CardDefinition::creature(
        OracleId::new("test-captain"),
        "Captain",
        "{0}",
        &["Pirate"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(
                ObjectFilter::creature()
                    .other()
                    .attacking_what_source_attacks(),
            )],
            Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
        )
        .with_text("test"),
    );
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, captain)
        .battlefield(P0, &[BEAR_CUB, HILL_GIANT])
        .permanent(P1, test_jace())
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let captain = s.find_on_battlefield_named(P0, "Captain").unwrap();
    let (cub, giant) = (bf(&s, P0, &BEAR_CUB), bf(&s, P0, &HILL_GIANT));
    let jace = AttackTarget::Planeswalker(
        s.permanents()
            .find(|o| o.card.has_type(CardType::Planeswalker))
            .unwrap()
            .id,
    );
    let player = AttackTarget::Player(P1);
    let declare = |targets: [AttackTarget; 3]| {
        let attackers = [captain, cub, giant]
            .into_iter()
            .zip(targets)
            .map(|(attacker, target)| AttackDeclaration { attacker, target })
            .collect();
        act(&s, GameAction::declare_attackers(P0, attackers).build())
    };
    for (targets, legal) in [
        ([player, player, jace], vec![cub]),
        ([jace, player, jace], vec![giant]),
        ([player, jace, jace], vec![]),
    ] {
        let s = declare(targets);
        for creature in [captain, cub, giant] {
            let chosen = apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(creature)],
                },
                &ApplyFlags::NONE,
            );
            assert_eq!(chosen.is_ok(), legal.contains(&creature));
        }
        assert_eq!(s.pending.is_none(), legal.is_empty(), "no legal target");
    }
    // The captain is dead as the ability resolves.
    let s = choose_targets(
        &declare([player, player, jace]),
        P0,
        vec![Target::Object(cub)],
    );
    let s = act(&s, GameAction::pass(P0));
    let s = play(&s, P1, &LIGHTNING_BOLT, vec![Target::Object(captain)]);
    assert!(s.object(captain).is_none());
    assert!(resolve_top(&s).has_keyword(cub, Keyword::Flying));
}

/// Rule 508.1d: "if that creature had to attack this combat" asks whether a
/// requirement to attack applied to the creature itself as it was declared
/// an attacker: it's goaded or attacks each combat if able. One on its
/// controller ("must attack with at least one creature") isn't one on it.
#[test]
fn rule_508_1d_whether_an_attacker_had_to_attack() {
    let watcher = CardDefinition::enchantment(OracleId::new("test-watcher"), "Watcher", "{0}")
        .with_ability(Ability::triggered_if(
            Trigger::deals_damage(
                ObjectFilter::creature(),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            Condition::Matches {
                what: Objects::Triggering,
                filter: ObjectFilter::in_zone(FilterZone::Any).events_during(
                    EventFilter::new(EventKind::Attacked).with(EventPredicate::HadToAttack),
                    EventRole::Object,
                    Window::ThisCombat,
                ),
            },
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Fixed(5),
            },
        ));
    let zealot =
        test_creature("Zealot", &[]).with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::AttacksEachCombatIfAble,
        }));
    let position = |theirs: Vec<CardDefinition>| {
        let mut s = Scenario::new()
            .step(Step::DeclareAttackers)
            .permanent(P0, watcher.clone())
            .permanent(P0, test_creature("Plain", &[]))
            .permanent(P0, zealot.clone());
        for card in theirs {
            s = s.permanent(P1, card);
        }
        s.build()
    };
    let life = |s: &GameState, names: &[&str]| {
        let ids: Vec<ObjectId> = names
            .iter()
            .map(|n| s.find_on_battlefield_named(P0, n).unwrap())
            .collect();
        let s = declare(s, &ids, Payment::default()).unwrap();
        advance_until(&s, |s| s.turn.step == Step::PostcombatMain)
            .player(P0)
            .life
    };
    let s = position(vec![]);
    assert_eq!(life(&s, &["Zealot"]), 25);
    assert_eq!(life(&s, &["Zealot", "Plain"]), 25, "Plain chose to attack");
    // The requirement on the player makes no creature have to attack.
    let s = position(vec![trove()]);
    assert_eq!(life(&s, &["Zealot", "Plain"]), 25);
}

/// Rules 702.3b / 609.4: "this creature can attack players who attacked you
/// during their last turn as though it didn't have defender" allows only
/// those players.
#[test]
fn defenders_that_may_attack_some_players() {
    let sentinel = || {
        CardDefinition::creature(
            OracleId::new("test-sentinel"),
            "Sentinel",
            "{0}",
            &["Wall"],
            0,
            4,
        )
        .with_keywords(&[Keyword::Defender])
        .with_ability(Ability::Static(
            StaticAbility::AttackPlayersAsThoughNoDefender {
                filter: ObjectFilter::attached_self(),
                players: Condition::Happened {
                    event: EventFilter::new(EventKind::Attacked).by(Who::You).with(
                        EventPredicate::ObjectAttackedPlayer(PlayerRef::EachOpponent),
                    ),
                    window: Window::YourLastTurn,
                },
            },
        ))
    };
    for attacks in [true, false] {
        let s = Scenario::new()
            .turn(2)
            .active_player(P1)
            .step(Step::DeclareAttackers)
            .battlefield(P1, &[BEAR_CUB])
            .permanent(P0, sentinel())
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build();
        let bear = bf(&s, P1, &BEAR_CUB);
        let sent: &[ObjectId] = if attacks { &[bear] } else { &[] };
        let s = attack(&s, P1, sent, P0);
        let s = advance_until(&s, |s| {
            s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain
        });
        let wall = s.find_on_battlefield_named(P0, "Sentinel").unwrap();
        let s = to_declare_attackers(&s);
        assert_eq!(try_declare_attack(&s, P0, &[wall], P1).is_ok(), attacks);
        let offered = queries::attack_options(&s, P0);
        assert_eq!(offered.iter().any(|o| o.attacker == wall), attacks);
    }
}

/// Rules 508.1h / 107.3c: "each creature with one or more counters on it
/// can't attack you unless its controller pays {X}, where X is the number
/// of counters on that creature": each attacker's own X, counting every
/// kind of counter; one without counters is free.
#[test]
fn rule_508_1h_a_cost_to_attack_about_the_attacking_creature() {
    let warden = CardDefinition::enchantment(OracleId::new("test-warden"), "Test Warden", "{0}")
        .with_ability(Ability::Static(
            StaticAbility::cost_to_attack(
                ObjectFilter::creature().with_any_counter(),
                Who::You,
                ManaCost::parse("{X}").unwrap(),
            )
            .with_x_is(Amount::Quantity {
                of: Objects::Affected,
                what: Quantity::TotalCounters,
            }),
        ));
    let at = |mana: u32| {
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB, HILL_GIANT])
            .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
            .counters(P0, &GRIZZLY_BEARS, CounterKind::Named("charge".into()), 2)
            .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
            .permanent(P1, warden.clone())
            .mana(P0, ManaType::Colorless, mana)
            .build()
    };
    let left = |s: GameState| s.player(P0).mana_pool.total();
    let s = at(0);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    assert!(declare(&s, &[giant], Payment::default()).is_ok());
    assert!(declare(&s, &[cub], Payment::default()).is_err());
    let s = at(3);
    assert_eq!(left(declare(&s, &[cub], Payment::from_pool()).unwrap()), 2);
    assert_eq!(
        left(declare(&s, &[bears, giant], Payment::from_pool()).unwrap()),
        0
    );
    assert!(declare(&s, &[bears, cub], Payment::from_pool()).is_err());
    let s = at(4);
    let s = declare(&s, &[bears, cub, giant], Payment::from_pool()).unwrap();
    assert_eq!(left(s), 0);
}
