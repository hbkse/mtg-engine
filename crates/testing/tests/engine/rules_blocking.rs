//! Declaring blockers: requirements maximized without breaking restrictions
//! (rule 509.1c, Lure), creatures that can block additional creatures
//! (509.1a as modified), and a blocker dividing its damage among the
//! attackers it blocks (510.1d).

use crate::cards::ids::*;

use crate::common::*;

use mtg_engine::state::ContinuousEffectKind;

use mtg_engine::*;

fn declare(s: &GameState, blocks: &[(ObjectId, ObjectId)]) -> Result<GameState, InvalidAction> {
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

fn to_blockers(s: &GameState, attackers: &[ObjectId]) -> GameState {
    let s = attack(s, P0, attackers, P1);
    advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    })
}

/// Rules 509.1a-b: who could block whom, whatever else blocks: not a tapped
/// creature, nor one without flying or reach a flyer. Menace (702.111b) asks
/// for a second blocker, which there may be; each could be one of them.
#[test]
fn block_options_are_the_blocks_each_creature_could_make() {
    let creature = |name: &str, keywords: &[Keyword]| {
        CardDefinition::creature(
            OracleId::new(format!("test-{name}")),
            name,
            "{1}",
            &[],
            2,
            2,
        )
        .with_keywords(keywords)
    };
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, creature("Flyer", &[Keyword::Flying]))
        .permanent(P0, creature("Menacer", &[Keyword::Menace]))
        .permanent(P0, creature("Stays Home", &[]))
        .permanent(P1, creature("Walker", &[]))
        .permanent(P1, creature("Archer", &[Keyword::Reach]))
        .permanent(
            P1,
            creature("Hydra", &[Keyword::Reach]).with_ability(Ability::Static(
                StaticAbility::Restriction {
                    filter: ObjectFilter::creature().this(),
                    restriction: Restriction::BlockAdditional(Amount::Fixed(1)),
                },
            )),
        )
        .battlefield_tapped(P1, &[BEAR_CUB])
        .build();
    let named = |player, name| s.find_on_battlefield_named(player, name).unwrap();
    let (flyer, menacer) = (named(P0, "Flyer"), named(P0, "Menacer"));
    let before = queries::block_options(&s, P1);
    assert_eq!(before, vec![], "nothing attacks yet");
    let s = to_blockers(&s, &[flyer, menacer]);
    let option = |blocker, attackers: &[ObjectId], most| queries::BlockOption {
        blocker,
        attackers: attackers.to_vec(),
        most,
    };
    assert_eq!(
        queries::block_options(&s, P1),
        vec![
            option(named(P1, "Walker"), &[menacer], 1),
            option(named(P1, "Archer"), &[flyer, menacer], 1),
            option(named(P1, "Hydra"), &[flyer, menacer], 2),
        ]
    );
    assert_eq!(queries::block_options(&s, P0), vec![]);
}

/// P0 attacks with two Bear Cubs, one enchanted with Lure; P1 has two
/// Bear Cubs and a tapped one.
fn lure_attack() -> (GameState, ObjectId, ObjectId, Vec<ObjectId>) {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB, BEAR_CUB])
        .attached(P0, &LURE, P0, &BEAR_CUB)
        .battlefield(P1, &[BEAR_CUB, BEAR_CUB])
        .battlefield_tapped(P1, &[BEAR_CUB])
        .build();
    let lure = s.find_on_battlefield(P0, &LURE).unwrap();
    let lured = s.object(lure).unwrap().attached_to.unwrap();
    let other = s
        .find_all_on_battlefield(P0, &BEAR_CUB)
        .into_iter()
        .find(|b| *b != lured)
        .unwrap();
    let defenders: Vec<ObjectId> = s
        .find_all_on_battlefield(P1, &BEAR_CUB)
        .into_iter()
        .filter(|b| !s.object(*b).unwrap().tapped)
        .collect();
    let s = to_blockers(&s, &[lured, other]);
    (s, lured, other, defenders)
}

#[test]
fn lure_every_creature_able_to_block_must_block_it() {
    let (s, lured, other, d) = lure_attack();
    // Rule 509.1c: fewer requirements obeyed than possible is illegal.
    assert!(matches!(
        declare(&s, &[]),
        Err(InvalidAction::IllegalBlocker { .. })
    ));
    assert!(declare(&s, &[(d[0], lured), (d[1], other)]).is_err());
    // Both untapped creatures block the Lure creature; the tapped one
    // isn't able to, so it has no requirement.
    let s = declare(&s, &[(d[0], lured), (d[1], lured)]).unwrap();
    assert_eq!(s.object(d[0]).unwrap().blocking, vec![lured]);
    assert_eq!(s.object(d[1]).unwrap().blocking, vec![lured]);
}

#[test]
fn a_creature_that_can_block_an_additional_creature() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB, BEAR_CUB, BEAR_CUB])
        .battlefield(P1, &[GHASTBARK_TWINS])
        .build();
    let bears = s.find_all_on_battlefield(P0, &BEAR_CUB);
    let twins = s.find_on_battlefield(P1, &GHASTBARK_TWINS).unwrap();
    let s = to_blockers(&s, &bears);
    // Rule 509.1a: one attacker per blocker, plus one more for the Twins.
    assert!(
        declare(
            &s,
            &[(twins, bears[0]), (twins, bears[1]), (twins, bears[2])]
        )
        .is_err()
    );
    let s = declare(&s, &[(twins, bears[0]), (twins, bears[1])]).unwrap();
    assert_eq!(s.object(twins).unwrap().blocking, vec![bears[0], bears[1]]);

    // Rule 510.1d: the Twins' 7 damage is divided as P1 chooses.
    let s = advance_until(&s, |s| {
        s.pending.is_some() || s.turn.step == Step::CombatDamage
    });
    let Some(Decision::AssignCombatDamage {
        player,
        attacker,
        amount,
        ..
    }) = s.pending.clone()
    else {
        panic!(
            "expected P1 to divide the Twins' damage, got {:?}",
            s.pending
        );
    };
    assert_eq!((player, attacker, amount), (P1, twins, 7));
    let s = apply(
        &s,
        GameAction::AssignCombatDamage {
            player: P1,
            assignment: vec![
                DamageAssignment {
                    target: Target::Object(bears[0]),
                    amount: 5,
                },
                DamageAssignment {
                    target: Target::Object(bears[1]),
                    amount: 2,
                },
            ],
        },
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert!(s.object(bears[0]).is_none() && s.object(bears[1]).is_none());
    assert_eq!(s.player(P1).life, 18, "the unblocked Bear Cub");
    assert_eq!(s.object(twins).unwrap().damage, 4);
}

#[test]
fn the_twins_must_block_the_lure_creature_and_may_block_another() {
    // Rule 509.1c: the Twins must block the Lure creature; blocking the
    // other one too breaks no requirement.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB, BEAR_CUB])
        .attached(P0, &LURE, P0, &BEAR_CUB)
        .battlefield(P1, &[GHASTBARK_TWINS])
        .build();
    let lure = s.find_on_battlefield(P0, &LURE).unwrap();
    let lured = s.object(lure).unwrap().attached_to.unwrap();
    let other = s
        .find_all_on_battlefield(P0, &BEAR_CUB)
        .into_iter()
        .find(|b| *b != lured)
        .unwrap();
    let twins = s.find_on_battlefield(P1, &GHASTBARK_TWINS).unwrap();
    let s = to_blockers(&s, &[lured, other]);
    assert!(declare(&s, &[(twins, other)]).is_err());
    assert!(declare(&s, &[(twins, lured)]).is_ok());
    assert!(declare(&s, &[(twins, lured), (twins, other)]).is_ok());
}

#[test]
fn lairwatch_giant_blocking_two_creatures_gains_first_strike() {
    // Rule 509.3e: counted as blockers are declared.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB, BEAR_CUB])
        .battlefield(P1, &[LAIRWATCH_GIANT])
        .build();
    let bears = s.find_all_on_battlefield(P0, &BEAR_CUB);
    let giant = s.find_on_battlefield(P1, &LAIRWATCH_GIANT).unwrap();
    let s = to_blockers(&s, &bears);
    let one = declare(&s, &[(giant, bears[0])]).unwrap();
    assert!(one.stack.is_empty());
    let two = declare(&s, &[(giant, bears[0]), (giant, bears[1])]).unwrap();
    assert_eq!(two.stack.len(), 1);
    let two = resolve_top(&two);
    assert!(two.has_keyword(giant, Keyword::FirstStrike));
}

#[test]
fn curtain_of_light_only_after_blockers_and_makes_an_attacker_blocked() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[PLAINS, PLAINS])
        .hand(P1, &[CURTAIN_OF_LIGHT, CURTAIN_OF_LIGHT])
        .library(P1, &[FOREST, FOREST])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let plains = s.find_all_on_battlefield(P1, &PLAINS);
    let s = attack(&s, P0, &[bear], P1);
    // Rule 506.8b: not before blockers are declared.
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    assert!(
        try_cast(
            &s,
            P1,
            &CURTAIN_OF_LIGHT,
            vec![Target::Object(bear)],
            Payment::tap(&plains)
        )
        .is_err()
    );
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = declare(&s, &[]).unwrap();
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    let s = resolve_top(&cast(
        &s,
        P1,
        &CURTAIN_OF_LIGHT,
        vec![Target::Object(bear)],
        Payment::tap(&plains),
    ));
    // Rule 509.1h: an effect made it blocked; nothing blocks it, so it
    // deals no damage (510.1c).
    assert!(s.object(bear).unwrap().blocked);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 20);
}

#[test]
fn void_winnower_opponents_cant_block_with_even_mana_values() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[VOID_WINNOWER, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB, FIRE_ELEMENTAL])
        .build();
    let attacker = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = to_blockers(&s, &[attacker]);
    let even = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert_eq!(s.object(even).unwrap().card.mana_value() % 2, 0);
    assert!(declare(&s, &[(even, attacker)]).is_err());
}

/// Rule 506.4d: with Spark Rupture, Ajani is a creature: it's attacked by one
/// Bear Cub and blocks the other. When Disenchant destroys Spark Rupture,
/// Ajani stops being a creature: it's no longer blocking (that Bear stays
/// blocked, 509.1h), but it's still being attacked.
#[test]
fn a_blocking_planeswalker_being_attacked_that_stops_being_a_creature() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[SPARK_RUPTURE, AJANI_CALLER_OF_THE_PRIDE, PLAINS, PLAINS],
        )
        .hand(P0, &[DISENCHANT])
        .battlefield(P1, &[BEAR_CUB, BEAR_CUB])
        .build();
    let ajani = s
        .find_on_battlefield(P0, &AJANI_CALLER_OF_THE_PRIDE)
        .unwrap();
    assert!(s.is_creature(ajani));
    let loyalty = s.object(ajani).unwrap().counter(&CounterKind::Loyalty);
    let bears = s.find_all_on_battlefield(P1, &BEAR_CUB);
    let s = apply(
        &s,
        GameAction::declare_attackers(
            P1,
            vec![
                AttackDeclaration {
                    attacker: bears[0],
                    target: AttackTarget::Planeswalker(ajani),
                },
                AttackDeclaration {
                    attacker: bears[1],
                    target: AttackTarget::Player(P0),
                },
            ],
        )
        .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P0, ajani, bears[1]);
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let rupture = s.find_on_battlefield(P0, &SPARK_RUPTURE).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DISENCHANT,
        vec![Target::Object(rupture)],
        Payment::tap(&plains),
    ));
    assert!(!s.is_creature(ajani));
    assert!(s.object(ajani).unwrap().blocking.is_empty());
    assert!(s.object(bears[1]).unwrap().blocked);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P0).life, 20, "the blocked Bear deals no damage");
    assert_eq!(
        s.object(ajani).unwrap().counter(&CounterKind::Loyalty),
        loyalty - 2,
        "still attacked"
    );
}

fn test_creature(name: &str, power: i32, keywords: &[Keyword]) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new(format!("test-{name}")),
        name,
        "{0}",
        &["Test"],
        power,
        power,
    )
    .with_keywords(keywords)
}

/// `restriction` on the creature itself.
fn restricted(card: CardDefinition, restriction: Restriction) -> CardDefinition {
    card.with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction,
    }))
}

/// Rule 509.1b: "can't be blocked by more than one creature" restricts the
/// declaration as a whole.
#[test]
fn a_creature_that_cant_be_blocked_by_more_than_one_creature() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(
            P0,
            restricted(test_creature("Loner", 4, &[]), Restriction::MaxBlockers(1)),
        )
        .battlefield(P1, &[BEAR_CUB, BEAR_CUB])
        .build();
    let loner = s.find_on_battlefield_named(P0, "Loner").unwrap();
    let d = s.find_all_on_battlefield(P1, &BEAR_CUB);
    let s = to_blockers(&s, &[loner]);
    assert!(matches!(
        declare(&s, &[(d[0], loner), (d[1], loner)]),
        Err(InvalidAction::IllegalBlocker { .. })
    ));
    let s = declare(&s, &[(d[0], loner)]).unwrap();
    assert_eq!(s.object(d[0]).unwrap().blocking, vec![loner]);
}

/// Rule 509.1b: "this token can block only creatures with flying".
#[test]
fn a_creature_that_can_block_only_creatures_with_flying() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, test_creature("Walker", 2, &[]))
        .permanent(P0, test_creature("Flier", 2, &[Keyword::Flying]))
        .permanent(
            P1,
            restricted(
                test_creature("Drone", 1, &[Keyword::Flying]),
                Restriction::can_block_only(ObjectFilter::creature().with_keyword(Keyword::Flying)),
            ),
        )
        .build();
    let walker = s.find_on_battlefield_named(P0, "Walker").unwrap();
    let flier = s.find_on_battlefield_named(P0, "Flier").unwrap();
    let drone = s.find_on_battlefield_named(P1, "Drone").unwrap();
    let s = to_blockers(&s, &[walker, flier]);
    assert!(matches!(
        declare(&s, &[(drone, walker)]),
        Err(InvalidAction::IllegalBlocker { .. })
    ));
    assert!(declare(&s, &[(drone, flier)]).is_ok());
}

/// Rule 509.1b: "can't block or be blocked by non-Spirit creatures" (a
/// restriction on the blocker and one on the attacker).
#[test]
fn a_spirit_that_cant_block_or_be_blocked_by_non_spirits() {
    let non_spirit = || ObjectFilter::creature().not_subtype("Spirit");
    let spirit = |name: &str| {
        restricted(
            restricted(
                test_creature(name, 1, &[]).with_subtypes(&["Spirit"]),
                Restriction::CantBlockCreatures(non_spirit()),
            ),
            Restriction::CantBeBlockedBy(non_spirit()),
        )
    };
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, test_creature("Walker", 2, &[]))
        .permanent(P0, spirit("Attacking Spirit"))
        .permanent(P1, spirit("Blocking Spirit"))
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let walker = s.find_on_battlefield_named(P0, "Walker").unwrap();
    let attacking = s.find_on_battlefield_named(P0, "Attacking Spirit").unwrap();
    let blocking = s.find_on_battlefield_named(P1, "Blocking Spirit").unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = to_blockers(&s, &[walker, attacking]);
    assert!(declare(&s, &[(blocking, walker)]).is_err());
    assert!(declare(&s, &[(bear, attacking)]).is_err());
    assert!(declare(&s, &[(blocking, attacking), (bear, walker)]).is_ok());
}

/// Rules 509.1b / 611.2: a resolved effect's restriction on the attacker:
/// "target creature can't be blocked this turn except by creatures with
/// haste". It's judged as blockers are declared.
#[test]
fn a_resolved_effect_can_restrict_what_blocks_a_creature() {
    let speed = CardDefinition::instant(OracleId::new("test-speed"), "Test Speed", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::restrict(
            Objects::Target(0),
            Restriction::CantBeBlockedBy(ObjectFilter::creature().without_keyword(Keyword::Haste)),
        ),
    );
    let s = Scenario::new()
        .step(Step::PrecombatMain)
        .permanent(P0, test_creature("Runner", 2, &[]))
        .card_in_hand(P0, speed)
        .battlefield(P1, &[BEAR_CUB])
        .permanent(P1, test_creature("Hasty", 2, &[Keyword::Haste]))
        .build();
    let runner = s.find_on_battlefield_named(P0, "Runner").unwrap();
    let card = s.find_in_hand_named(P0, "Test Speed").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(runner)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = to_blockers(&s, &[runner]);
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let hasty = s.find_on_battlefield_named(P1, "Hasty").unwrap();
    assert!(declare(&s, &[(bear, runner)]).is_err());
    assert!(declare(&s, &[(hasty, runner)]).is_ok());
}

/// Rule 509.1b: "creatures with flying can't block creatures you control"
/// (a static ability restricting other players' creatures, judged for its
/// controller).
#[test]
fn flying_creatures_cant_block_creatures_you_control() {
    let storm = CardDefinition::enchantment(OracleId::new("test-storm"), "Test Storm", "{0}")
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::creature().with_keyword(Keyword::Flying),
            restriction: Restriction::CantBlockCreatures(ObjectFilter::creature().you_control()),
        }));
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, storm)
        .battlefield(P0, &[BEAR_CUB])
        .permanent(P1, test_creature("Bird", 1, &[Keyword::Flying]))
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let attacker = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bird = s.find_on_battlefield_named(P1, "Bird").unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = to_blockers(&s, &[attacker]);
    assert!(declare(&s, &[(bird, attacker)]).is_err());
    assert!(declare(&s, &[(bear, attacker)]).is_ok());
}

/// Rules 509.1h / 506.4: "creatures that were blocked by that creature
/// this combat" are the attackers it blocked, even once it has left the
/// battlefield (judged by this combat's blocks), and no others.
#[test]
fn rule_509_1h_creatures_blocked_by_a_creature_this_combat() {
    let ride = CardDefinition::instant(OracleId::new("test-ride"), "Test Ride", "{R}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().is_blocking())],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::gain_keyword(
                Objects::Matching(
                    ObjectFilter::creature()
                        .blocked_by(ObjectFilter::creature().with(Predicate::IsTarget(0))),
                ),
                Keyword::Trample,
            ),
        ]),
    );
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB, BEAR_CUB, BEAR_CUB])
        .card_in_hand(P0, ride)
        .battlefield(P0, &[MOUNTAIN])
        .battlefield(P1, &[GHASTBARK_TWINS])
        .build();
    let bears = s.find_all_on_battlefield(P0, &BEAR_CUB);
    let twins = s.find_on_battlefield(P1, &GHASTBARK_TWINS).unwrap();
    let s = to_blockers(&s, &bears);
    let s = declare(&s, &[(twins, bears[0]), (twins, bears[1])]).unwrap();
    let card = s.find_in_hand_named(P0, "Test Ride").unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(twins)],
            Payment::tap(&[mountain]),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P1, &GHASTBARK_TWINS).is_none());
    assert!(s.has_keyword(bears[0], Keyword::Trample));
    assert!(s.has_keyword(bears[1], Keyword::Trample));
    assert!(
        !s.has_keyword(bears[2], Keyword::Trample),
        "not blocked by it"
    );
}

/// Rule 509.1c: "must be blocked by [a Human] if able" is one requirement,
/// obeyed only by a matching creature blocking it: blocking it with a
/// non-Human doesn't obey it, and with no Human able to block it asks
/// nothing.
#[test]
fn rule_509_1c_must_be_blocked_by_a_matching_creature_if_able() {
    let cleaver = CardDefinition::enchantment(OracleId::new("test-cleaver"), "Test Cleaver", "{3}")
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::creature().you_control(),
            restriction: Restriction::MustBeBlockedByIfAble(
                ObjectFilter::creature().subtype("Human"),
            ),
        }));
    let human = CardDefinition::creature(
        OracleId::new("test-human"),
        "Test Human",
        "{W}",
        &["Human"],
        1,
        1,
    );
    let board = |with_human: bool| {
        let mut b = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[HILL_GIANT])
            .permanent(P0, cleaver.clone())
            .battlefield(P1, &[GRIZZLY_BEARS]);
        if with_human {
            b = b.permanent(P1, human.clone());
        }
        let s = b.build();
        let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
        (to_blockers(&s, &[giant]), giant)
    };
    let (s, _) = board(false);
    assert!(declare(&s, &[]).is_ok(), "no Human can block it");
    let (s, giant) = board(true);
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let human = s.find_on_battlefield_named(P1, "Test Human").unwrap();
    assert!(declare(&s, &[]).is_err(), "the Human must block it");
    assert!(
        declare(&s, &[(bears, giant)]).is_err(),
        "a non-Human doesn't obey it"
    );
    assert!(declare(&s, &[(human, giant)]).is_ok());
    assert!(declare(&s, &[(human, giant), (bears, giant)]).is_ok());
}

/// Rules 702.118 / 702.1: skulk is a keyword ability a filter can ask about
/// ("if a creature you control has skulk").
#[test]
fn rule_702_118_skulk_is_a_keyword_ability_filters_see() {
    let skulker = CardDefinition::creature(
        OracleId::new("test-skulker"),
        "Test Skulker",
        "{B}",
        &["Rogue"],
        1,
        1,
    )
    .with_ability(Ability::skulk());
    let s = Scenario::new()
        .permanent(P0, skulker)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .build();
    let skulker = s.find_on_battlefield_named(P0, "Test Skulker").unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let with_skulk =
        ObjectFilter::creature().with(Predicate::WithKeywordAbility(KeywordAbility::Skulk));
    let matching = s.objects_matching(&with_skulk, P0, None);
    assert!(matching.contains(&skulker));
    assert!(!matching.contains(&bears));
}

/// Rules 702.17b, 702.9b, 509.1b: "can block Dragons as though it had
/// reach" lets it block a flying Dragon, not another flier.
#[test]
fn rule_702_17b_block_as_though_it_had_reach() {
    let flier = |id: &str, subtype: &str| {
        CardDefinition::creature(OracleId::new(id), id, "{3}", &[subtype], 2, 2)
            .with_keywords(&[Keyword::Flying])
    };
    let hunter = CardDefinition::creature(
        OracleId::new("test-dragon-hunter"),
        "Test Dragon Hunter",
        "{W}",
        &["Human", "Warrior"],
        2,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::BlockAsThoughReach(ObjectFilter::creature().subtype("Dragon")),
    }));
    let s = Scenario::new()
        .permanent(P1, hunter)
        .permanent(P0, flier("Test Dragon", "Dragon"))
        .permanent(P0, flier("Test Bird", "Bird"))
        .build();
    let hunter = s
        .find_on_battlefield_named(P1, "Test Dragon Hunter")
        .unwrap();
    let dragon = s.find_on_battlefield_named(P0, "Test Dragon").unwrap();
    let bird = s.find_on_battlefield_named(P0, "Test Bird").unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[dragon, bird], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(declare(&s, &[(hunter, bird)]).is_err(), "not a Dragon");
    assert!(declare(&s, &[(hunter, dragon)]).is_ok());
}

/// Rules 509.1g / 509.1h: "a creature that blocked or was blocked by a
/// Zombie this turn": after combat, the attacker a Zombie blocked matches,
/// and so does the creature that blocked a Zombie attacker; a creature
/// that blocked something else doesn't, nor do the Zombies.
#[test]
fn rule_509_1h_blocked_or_was_blocked_by_this_turn() {
    let zombie = |id: &str, name: &str| {
        CardDefinition::creature(OracleId::new(id), name, "{1}{B}", &["Zombie"], 0, 4)
    };
    let s = at_declare_attackers(
        &Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
            .permanent(P0, zombie("test-walker", "Walker"))
            .permanent(P1, zombie("test-wall", "Wall"))
            .battlefield(P1, &[HILL_GIANT, CRAW_WURM])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build(),
    );
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let walker = s.find_on_battlefield_named(P0, "Walker").unwrap();
    let wall = s.find_on_battlefield_named(P1, "Wall").unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let wurm = s.find_on_battlefield(P1, &CRAW_WURM).unwrap();
    let s = attack(&s, P0, &[bears, cub, walker], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let blocks = vec![
        BlockDeclaration {
            blocker: wall,
            attacker: bears,
        },
        BlockDeclaration {
            blocker: giant,
            attacker: walker,
        },
        BlockDeclaration {
            blocker: wurm,
            attacker: cub,
        },
    ];
    let s = act(&s, GameAction::declare_blockers(P1, blocks).build());
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    let filter = ObjectFilter::creature()
        .blocked_or_blocked_by_this_turn(ObjectFilter::creature().subtype("Zombie"));
    let mut matching = s.objects_matching(&filter, P0, None);
    matching.sort();
    let mut expected = vec![bears, giant];
    expected.sort();
    assert_eq!(matching, expected);
}

/// "{0}: Creatures your opponents control block this turn if able, and you
/// choose how those creatures block."
fn block_commander() -> CardDefinition {
    CardDefinition::artifact(
        OracleId::new("test-block-commander"),
        "Block Commander",
        "{0}",
    )
    .with_ability(Ability::activated(
        vec![Cost::Mana(ManaCost::parse("{0}").unwrap())],
        vec![],
        Effect::seq(vec![
            Effect::restrict(
                Objects::Matching(ObjectFilter::creature().opponent_controls()),
                Restriction::BlocksIfAble,
            ),
            Effect::this_turn_only(StaticAbility::ChoosesOpponentsBlocks),
        ]),
    ))
}

/// P0 activates the Block Commander in their main phase, then attacks
/// with `attackers` (by card) and the game runs to the blockers.
fn commanded_blocks(
    p0: &[OracleId],
    p1: Scenario,
    attackers: &[OracleId],
) -> (GameState, Vec<ObjectId>) {
    let s = p1
        .permanent(P0, block_commander())
        .battlefield(P0, p0)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let commander = s.find_on_battlefield_named(P0, "Block Commander").unwrap();
    let s = resolve_top(&activate(&s, P0, commander, 0, vec![], Payment::from_pool()).unwrap());
    let s = to_declare_attackers(&s);
    let ids: Vec<ObjectId> = attackers
        .iter()
        .map(|c| s.find_on_battlefield(P0, c).unwrap())
        .collect();
    let s = attack(&s, P0, &ids, P1);
    (to_declare_blockers(&s), ids)
}

/// Rules 509.1 / 509.1a-c: "you choose how those creatures block": the
/// attacking player declares the defending player's blockers (the defending
/// player can't); the declaration must still be legal and obey as many
/// requirements as it can ("block this turn if able").
#[test]
fn rule_509_1_another_player_declares_the_defending_players_blockers() {
    let (s, attackers) = commanded_blocks(
        &[HILL_GIANT],
        Scenario::new().battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS]),
        &[HILL_GIANT],
    );
    assert_eq!(
        s.pending,
        Some(Decision::DeclareBlockers {
            player: P0,
            defending: Some(P1),
            proposed: vec![],
        })
    );
    // The request says whose creatures block.
    assert_eq!(
        queries::request(&s).unwrap().asked,
        queries::Asked::Blockers {
            defending: P1,
            proposed: vec![],
        }
    );
    let giant = attackers[0];
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    assert!(matches!(
        try_declare_blocks(&s, P1, &[(cub, giant)]),
        Err(InvalidAction::WrongPlayer { .. })
    ));
    // Rule 509.1c: both are able to block and must.
    let refused = |blocks: &[(ObjectId, ObjectId)]| {
        let refusal = try_declare_blocks(&s, P0, blocks).unwrap_err();
        refusal.in_words(&s)
    };
    let must = "it blocks if able (rule 509.1c)";
    assert!(refused(&[]).starts_with(&format!("Bear Cub: {must}")));
    assert!(refused(&[(cub, giant)]).starts_with(&format!("Savannah Lions: {must}")));
    let s = try_declare_blocks(&s, P0, &[(cub, giant), (lions, giant)]).unwrap();
    assert_eq!(s.object(cub).unwrap().blocking, vec![giant]);
    assert_eq!(s.object(lions).unwrap().blocking, vec![giant]);
    assert!(s.object(giant).unwrap().blocked);
}

/// Rule 509.1b: restrictions still apply: P0 can't have P1's creature
/// block a creature it can't block (flying), and a creature that can't
/// block isn't required to.
#[test]
fn rule_509_1b_the_chosen_blocks_obey_restrictions() {
    let (s, attackers) = commanded_blocks(
        &[SERRA_ANGEL, HILL_GIANT],
        Scenario::new().battlefield(P1, &[BEAR_CUB]),
        &[SERRA_ANGEL, HILL_GIANT],
    );
    let (angel, giant) = (attackers[0], attackers[1]);
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(
        try_declare_blocks(&s, P0, &[(cub, angel)]).is_err(),
        "flying"
    );
    let s = try_declare_blocks(&s, P0, &[(cub, giant)]).unwrap();
    assert_eq!(s.object(cub).unwrap().blocking, vec![giant]);
}

/// Rules 509.1d-f: a cost to block is the defending player's to pay or
/// refuse; refused, the attacking player chooses the blocks again (the
/// requirement doesn't make anyone pay, 509.1c).
#[test]
fn rule_509_1d_the_defending_player_pays_or_refuses_a_cost_to_block() {
    let (s, attackers) = commanded_blocks(
        &[ARCHANGEL_OF_TITHES],
        Scenario::new().battlefield(P1, &[SKYRAKER_GIANT, FOREST]),
        &[ARCHANGEL_OF_TITHES],
    );
    let angel = attackers[0];
    let giant = s.find_on_battlefield(P1, &SKYRAKER_GIANT).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    // No block is legal too: the requirement doesn't count a block that
    // needs a cost paid.
    assert!(try_declare_blocks(&s, P0, &[]).is_ok());
    let s = try_declare_blocks(&s, P0, &[(giant, angel)]).unwrap();
    let proposal = vec![BlockDeclaration {
        blocker: giant,
        attacker: angel,
    }];
    assert_eq!(
        s.pending,
        Some(Decision::DeclareBlockers {
            player: P1,
            defending: None,
            proposed: proposal.clone(),
        })
    );
    assert_eq!(
        queries::request(&s).unwrap().asked,
        queries::Asked::Blockers {
            defending: P1,
            proposed: proposal.clone(),
        }
    );
    assert!(s.object(giant).unwrap().blocking.is_empty(), "not yet");
    // Refused: P0 chooses again.
    let refused = try_declare_blocks(&s, P1, &[]).unwrap();
    assert_eq!(
        refused.pending,
        Some(Decision::DeclareBlockers {
            player: P0,
            defending: Some(P1),
            proposed: vec![],
        })
    );
    // Accepted, the cost must be paid in full (509.1f).
    assert!(
        try_declare_blocks(&s, P1, &[(giant, angel)]).is_err(),
        "unpaid"
    );
    // Paid: the blocks are made.
    let paid = apply(
        &s,
        GameAction::declare_blockers(P1, proposal)
            .payment(Payment::tap(&[forest]))
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert_eq!(paid.object(giant).unwrap().blocking, vec![angel]);
    assert!(paid.object(forest).unwrap().tapped);
}

/// Rules 509.1 / 511.3: "you choose which creatures block this combat":
/// the choice lasts for this combat phase only, a "this turn" one for the
/// turn.
#[test]
fn rule_511_3_choosing_blocks_this_combat_ends_with_the_combat_phase() {
    let rules_after_combat = |effect: Effect| {
        let s = Scenario::new()
            .permanent(
                P0,
                CardDefinition::artifact(OracleId::new("test-tactician"), "Tactician", "{0}")
                    .with_ability(Ability::activated(
                        vec![Cost::Mana(ManaCost::parse("{0}").unwrap())],
                        vec![],
                        effect.clone(),
                    )),
            )
            .battlefield(P0, &[HILL_GIANT])
            .battlefield(P1, &[BEAR_CUB])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build();
        let t = s.find_on_battlefield_named(P0, "Tactician").unwrap();
        let s = resolve_top(&activate(&s, P0, t, 0, vec![], Payment::from_pool()).unwrap());
        let s = to_declare_attackers(&s);
        let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
        let s = to_declare_blockers(&attack(&s, P0, &[giant], P1));
        assert_eq!(s.pending.as_ref().map(|d| d.player()), Some(P0));
        let s = try_declare_blocks(&s, P0, &[]).unwrap();
        advance_until(&s, |s| s.turn.step == Step::PostcombatMain)
            .command
            .len()
    };
    assert_eq!(
        rules_after_combat(Effect::UntilEndOfCombat(Box::new(Effect::this_turn_only(
            StaticAbility::ChoosesOpponentsBlocks
        )))),
        0
    );
    assert_eq!(
        rules_after_combat(Effect::this_turn_only(
            StaticAbility::ChoosesOpponentsBlocks
        )),
        1
    );
}

/// A free activated ability: "Remove target blocking creature from
/// combat. Creatures it was blocking that hadn't become blocked by another
/// creature this combat become unblocked, then it blocks an attacking
/// creature of your choice."
fn warlord_card() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-warlord"),
        "Warlord",
        "{0}",
        &["Human"],
        3,
        2,
    )
    .with_ability(Ability::activated(
        vec![],
        vec![TargetSpec::object(ObjectFilter::creature().is_blocking())],
        Effect::seq(vec![
            Effect::RemoveFromCombatAndUnblock(Objects::Target(0)),
            Effect::choose_objects(
                PlayerRef::Controller,
                ObjectFilter::creature().attacking(),
                1,
            )
            .named("chosen"),
            Effect::BlockCreature {
                blocker: Objects::Target(0),
                attacker: Objects::named("chosen"),
            },
        ]),
    ))
}

/// Rules 506.4 / 509.1h / 509.3a-d: an effect removes a blocker from
/// combat, the attacker only it blocked becomes unblocked (and deals its
/// damage to the player, 510.1b), and the blocker then blocks another
/// attacker, which becomes blocked: its "becomes blocked" and the
/// blocker's "blocks" abilities trigger (Balduvian Warlord's rulings).
/// An attacker another creature also blocked this combat stays blocked.
#[test]
fn rule_509_1h_a_blocker_removed_from_combat_then_blocks_another_attacker() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, warlord_card())
        .battlefield(P0, &[BEAR_CUB, BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS, GRIZZLY_BEARS])
        .build();
    let warlord = s.find_on_battlefield_named(P0, "Warlord").unwrap();
    let attackers = s.find_all_on_battlefield(P0, &BEAR_CUB);
    let blockers = s.find_all_on_battlefield(P1, &GRIZZLY_BEARS);
    let s = to_blockers(&s, &attackers);
    let s = declare(&s, &[(blockers[0], attackers[0])]).unwrap();
    let s = advance_until(&s, |s| s.priority == Some(P0));
    let s = activate(
        &s,
        P0,
        warlord,
        0,
        vec![Target::Object(blockers[0])],
        Payment::default(),
    )
    .unwrap();
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![attackers[1]]);
    assert!(!s.object(attackers[0]).unwrap().blocked, "unblocked");
    assert!(s.object(attackers[0]).unwrap().is_attacking());
    assert!(s.object(attackers[1]).unwrap().blocked);
    assert_eq!(s.object(blockers[0]).unwrap().blocking, vec![attackers[1]]);
    assert!(s.history.this_turn.iter().any(|e| matches!(e,
        GameEvent::Blocks { blocks, newly_blocked, .. }
            if *blocks == vec![(blockers[0], attackers[1])] && *newly_blocked == vec![attackers[1]])));
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 18, "the unblocked Bear Cub's damage");

    // Blocked by two: removing one leaves it blocked.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, warlord_card())
        .battlefield(P0, &[BEAR_CUB, BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS, GRIZZLY_BEARS])
        .build();
    let warlord = s.find_on_battlefield_named(P0, "Warlord").unwrap();
    let attackers = s.find_all_on_battlefield(P0, &BEAR_CUB);
    let blockers = s.find_all_on_battlefield(P1, &GRIZZLY_BEARS);
    let s = to_blockers(&s, &attackers);
    let s = declare(
        &s,
        &[(blockers[0], attackers[0]), (blockers[1], attackers[0])],
    )
    .unwrap();
    let s = advance_until(&s, |s| s.priority == Some(P0));
    let s = activate(
        &s,
        P0,
        warlord,
        0,
        vec![Target::Object(blockers[0])],
        Payment::default(),
    )
    .unwrap();
    let s = choose(&resolve_top(&s), P0, vec![attackers[0]]);
    assert!(s.object(attackers[0]).unwrap().blocked);
    assert!(!s.object(attackers[1]).unwrap().blocked);
}

/// Rules 509.1g / 509.1h: "each creature it blocked this turn" looks one way:
/// the attacker is blocked by the blocker, never the other way round, and
/// still is once combat is over.
#[test]
fn creatures_blocked_by_this_turn_are_only_the_attackers() {
    let blocked = CardDefinition::sorcery(OracleId::new("test-blocked"), "Blocked", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::Destroy(Objects::Matching(
            ObjectFilter::creature()
                .blocked_by_this_turn(ObjectFilter::creature().with(Predicate::IsTarget(0))),
        )),
    );
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, RUNE_SEALED_WALL])
        .card_in_hand(P0, blocked)
        .step(Step::DeclareAttackers)
        .build();
    let attacker = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let blocker = s.find_on_battlefield(P1, &RUNE_SEALED_WALL).unwrap();
    let card = s.player(P0).hand[0];
    let s = to_declare_blockers(&attack(&s, P0, &[attacker], P1));
    let s = try_declare_blocks(&s, P1, &[(blocker, attacker)]).unwrap();
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    let name = |s: &GameState, target| {
        let action = GameAction::cast(P0, card)
            .targets(vec![Target::Object(target)])
            .build();
        resolve_top(&act(s, action))
    };
    let after = name(&s, attacker);
    assert!(
        after.object(blocker).is_some(),
        "the attacker blocked nothing"
    );
    let after = name(&s, blocker);
    assert!(after.object(attacker).is_none(), "it blocked this one");
    assert!(after.object(blocker).is_some());
}

/// Rule 509.1g: "all creatures that blocked it this turn" are the blockers of
/// that attacker alone, and still are once combat is over.
#[test]
fn creatures_that_blocked_this_turn_are_only_that_attackers_blockers() {
    let blockers = CardDefinition::sorcery(OracleId::new("test-blockers"), "Blockers", "{0}")
        .spell(
            vec![TargetSpec::creature()],
            Effect::Destroy(Objects::Matching(
                ObjectFilter::creature()
                    .blocked_this_turn(ObjectFilter::creature().with(Predicate::IsTarget(0))),
            )),
        );
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, GRIZZLY_BEARS])
        .battlefield(P1, &[RUNE_SEALED_WALL, RUNE_SEALED_WALL, RUNE_SEALED_WALL])
        .card_in_hand(P0, blockers)
        .step(Step::DeclareAttackers)
        .build();
    let (attackers, walls): (Vec<_>, Vec<_>) = s
        .battlefield
        .iter()
        .partition(|id| s.object(**id).unwrap().controller == P0);
    let card = s.player(P0).hand[0];
    let s = to_declare_blockers(&attack(&s, P0, &attackers, P1));
    let blocks = [(walls[0], attackers[0]), (walls[1], attackers[1])];
    let s = try_declare_blocks(&s, P1, &blocks).unwrap();
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    let name = |target| {
        let action = GameAction::cast(P0, card)
            .targets(vec![Target::Object(target)])
            .build();
        let s = resolve_top(&act(&s, action));
        walls
            .iter()
            .map(|w| s.object(*w).is_some())
            .collect::<Vec<_>>()
    };
    assert_eq!(name(attackers[0]), [false, true, true]);
    assert_eq!(name(attackers[1]), [true, false, true]);
    assert_eq!(name(walls[0]), [true, true, true], "nothing blocked it");
}

/// Rules 509.1g / 506.4: a blocking creature stays one when the attacker it
/// blocks dies or stops being a creature (and so leaves combat).
#[test]
fn rule_509_1g_a_blocker_keeps_blocking_when_its_attacker_leaves_combat() {
    let ping = CardDefinition::instant(OracleId::new("test-ping"), "Test Ping", "{0}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().is_blocking())],
        Effect::damage(1, 0),
    );
    let petrify = CardDefinition::instant(OracleId::new("test-petrify"), "Test Petrify", "{0}")
        .spell(
            vec![TargetSpec::creature()],
            Effect::until_end_of_turn(
                Objects::Target(0),
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    set_types: Some(vec![CardType::Artifact]),
                    ..Default::default()
                }),
            ),
        );
    let kill = CardDefinition::instant(OracleId::new("test-kill"), "Test Kill", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::Destroy(Objects::Target(0)),
    );
    for (removal, name) in [(petrify, "Test Petrify"), (kill, "Test Kill")] {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[BEAR_CUB])
            .battlefield(P1, &[GRIZZLY_BEARS, GHASTBARK_TWINS])
            .card_in_hand(P0, ping.clone())
            .card_in_hand(P0, removal)
            .build();
        let attacker = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        let blocker = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
        let other = s.find_on_battlefield(P1, &GHASTBARK_TWINS).unwrap();
        let s = to_blockers(&s, &[attacker]);
        let s = declare(&s, &[(blocker, attacker)]).unwrap();
        let play = |s: &GameState, name: &str, target| {
            let card = s.find_in_hand_named(P0, name).unwrap();
            cast_from(
                s,
                P0,
                card,
                vec![Target::Object(target)],
                Payment::default(),
            )
        };
        let s = resolve_top(&play(&s, name, attacker).unwrap());
        assert!(play(&s, "Test Ping", other).is_err());
        assert!(play(&s, "Test Ping", blocker).is_ok(), "{name}");
    }
}

/// Rules 506.4 / 509.1g: once an attacker is removed from combat, nothing is
/// blocking it and it isn't blocked by anything, though its blocker is still a
/// blocking creature and what "was blocked by it this combat" still says so.
/// Each filter is counted by an ability of the attacker and of the blocker.
#[test]
fn rule_506_4_nothing_blocks_an_attacker_removed_from_combat() {
    let life_for_each = |filter: ObjectFilter| {
        Ability::activated(
            vec![],
            vec![TargetSpec::creature()],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Aggregate {
                    over: Objects::Matching(filter),
                    what: Aggregate::Count,
                },
            },
        )
    };
    let the_target = || ObjectFilter::creature().with(Predicate::IsTarget(0));
    let filters = [
        ObjectFilter::creature().in_combat_with_source(),
        ObjectFilter::creature().blocking(the_target()),
        ObjectFilter::creature().being_blocked_by(the_target()),
        ObjectFilter::creature().blocked_by(the_target()),
        ObjectFilter::creature().blocking(ObjectFilter::creature()),
        ObjectFilter::creature().blocked_or_blocked_by_this_combat(the_target()),
    ];
    let mut counter = test_creature("Counter", 2, &[]).with_ability(Ability::activated(
        vec![],
        vec![],
        Effect::RemoveFromCombat(Objects::This),
    ));
    for filter in filters {
        counter = counter.with_ability(life_for_each(filter));
    }
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, counter.clone())
        .permanent(P1, counter)
        .build();
    let attacker = s.find_on_battlefield_named(P0, "Counter").unwrap();
    let blocker = s.find_on_battlefield_named(P1, "Counter").unwrap();
    let s = declare(&to_blockers(&s, &[attacker]), &[(blocker, attacker)]).unwrap();
    // What each filter counts, for `source`'s ability about `target`.
    let counts = |s: &GameState, player: PlayerId, source: ObjectId, target: ObjectId| {
        let s = if player == P0 {
            s.clone()
        } else {
            act(s, GameAction::pass(P0))
        };
        (1..=6)
            .map(|i| {
                let on = vec![Target::Object(target)];
                let s = activate(&s, player, source, i, on, Payment::default()).unwrap();
                resolve_top(&s).player(player).life - s.player(player).life
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(counts(&s, P0, attacker, attacker), [1, 1, 0, 0, 1, 1]);
    assert_eq!(counts(&s, P1, blocker, blocker), [1, 0, 1, 1, 1, 1]);
    let remove = |s: &GameState, player: PlayerId, id: ObjectId| {
        let s = if player == P0 {
            s.clone()
        } else {
            act(s, GameAction::pass(P0))
        };
        resolve_top(&activate(&s, player, id, 0, vec![], Payment::default()).unwrap())
    };
    let gone = remove(&s, P0, attacker);
    assert_eq!(counts(&gone, P0, attacker, attacker), [0, 0, 0, 0, 1, 1]);
    assert_eq!(counts(&gone, P1, blocker, blocker), [0, 0, 0, 1, 1, 1]);
    let gone = remove(&s, P1, blocker);
    assert_eq!(counts(&gone, P0, attacker, attacker), [0, 0, 0, 0, 0, 1]);
    assert_eq!(counts(&gone, P1, blocker, blocker), [0, 0, 0, 1, 0, 1]);
}

/// Rules 704.3 / 603.10a: a creature destroyed at the same time as the
/// attacker it blocks regenerates was still blocking it: "whenever a creature
/// blocking this creature dies" triggers.
#[test]
fn rule_603_10a_a_blocker_dying_as_the_attacker_regenerates_was_blocking_it() {
    let marauder = test_creature("Marauder", 2, &[])
        .with_ability(Ability::activated(
            vec![],
            vec![],
            Effect::regenerate(Objects::This),
        ))
        .with_ability(Ability::triggered(
            Trigger::dies(ObjectFilter::creature().in_combat_with_source()),
            vec![],
            Effect::gain_life(1),
        ));
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, marauder)
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let attacker = s.find_on_battlefield_named(P0, "Marauder").unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = declare(&to_blockers(&s, &[attacker]), &[(bear, attacker)]).unwrap();
    let s = resolve_top(&activate(&s, P0, attacker, 0, vec![], Payment::default()).unwrap());
    let s = advance_until(&s, |s| {
        !s.stack.is_empty() || s.turn.step == Step::EndOfCombat
    });
    assert!(
        s.object(attacker)
            .is_some_and(|o| o.tapped && !o.is_attacking())
    );
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert_eq!(resolve_top(&s).player(P0).life, 21);
}

/// Rule 509.1: "the attacking player chooses how each creature blocks each
/// combat": the active player declares the blockers, whoever controls the
/// effect.
#[test]
fn rule_509_1_the_attacking_player_declares_the_blockers() {
    let plans = CardDefinition::enchantment(OracleId::new("test-plans"), "Plans", "{0}")
        .with_ability(Ability::Static(StaticAbility::AttackingPlayerChoosesBlocks));
    for controller in [P0, P1] {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .permanent(controller, plans.clone())
            .battlefield(P0, &[HILL_GIANT])
            .battlefield(P1, &[BEAR_CUB])
            .build();
        let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
        let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
        let s = to_declare_blockers(&attack(&s, P0, &[giant], P1));
        assert!(try_declare_blocks(&s, P1, &[(cub, giant)]).is_err());
        let s = try_declare_blocks(&s, P0, &[(cub, giant)]).unwrap();
        assert_eq!(s.object(cub).unwrap().blocking, vec![giant]);
    }
}

/// Rules 509.3b / 509.3d / 509.3f: "becomes blocked by / blocks a creature
/// with lesser power": the filter on the other creature reads the one it's
/// blocked by or blocks, as blockers are declared.
#[test]
fn rule_509_3f_a_block_trigger_comparing_the_two_creatures() {
    let lesser = || {
        ObjectFilter::creature().max_power_amount(Amount::Minus(
            Box::new(Amount::Quantity {
                of: Objects::TriggeringOther,
                what: Quantity::Power,
            }),
            Box::new(Amount::Fixed(1)),
        ))
    };
    let no_quarter =
        CardDefinition::enchantment(OracleId::new("test-no-quarter"), "No Mercy", "{0}")
            .with_ability(Ability::triggered(
                Trigger::BecomesBlocked {
                    what: ObjectFilter::creature(),
                    each_creature: true,
                    by: Some(lesser()),
                },
                vec![],
                Effect::Destroy(Objects::Triggering),
            ))
            .with_ability(Ability::triggered(
                Trigger::Blocks {
                    what: ObjectFilter::creature(),
                    each_creature: true,
                    blocked: Some(lesser()),
                },
                vec![],
                Effect::Destroy(Objects::Triggering),
            ));
    // The attacker, the blocker, and which is destroyed.
    for (attacker, blocker, dies) in [
        (HILL_GIANT, BEAR_CUB, Some(BEAR_CUB)),
        (BEAR_CUB, HILL_GIANT, Some(BEAR_CUB)),
        (BEAR_CUB, GRIZZLY_BEARS, None),
    ] {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .permanent(P0, no_quarter.clone())
            .battlefield(P0, std::slice::from_ref(&attacker))
            .battlefield(P1, std::slice::from_ref(&blocker))
            .build();
        let a = s.find_on_battlefield(P0, &attacker).unwrap();
        let b = s.find_on_battlefield(P1, &blocker).unwrap();
        let s = to_declare_blockers(&attack(&s, P0, &[a], P1));
        let s = block(&s, P1, b, a);
        assert_eq!(s.stack.len(), usize::from(dies.is_some()));
        let s = resolve_stack(&s);
        assert_eq!(s.object(a).is_none(), dies.as_ref() == Some(&attacker));
        assert_eq!(s.object(b).is_none(), dies.as_ref() == Some(&blocker));
    }
}

/// Masako the Humorless: tapped creatures you control can block as though
/// they were untapped (rule 509.1a, 609.4); they still can't block what they
/// couldn't otherwise, and blocking doesn't untap them.
#[test]
fn tapped_creatures_block_as_though_untapped() {
    let build = |masako: bool| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[HILL_GIANT, STORM_CROW])
            .battlefield_tapped(P1, &[GRIZZLY_BEARS]);
        let s = if masako {
            s.battlefield(P1, &[MASAKO_THE_HUMORLESS])
        } else {
            s
        };
        let s = s.build();
        let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
        let crow = s.find_on_battlefield(P0, &STORM_CROW).unwrap();
        let s = attack(&s, P0, &[giant, crow], P1);
        (to_declare_blockers_or_end(&s), giant, crow)
    };
    let (s, giant, crow) = build(true);
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(try_declare_blocks(&s, P1, &[(bears, crow)]).is_err());
    let blocked = try_declare_blocks(&s, P1, &[(bears, giant)]).unwrap();
    assert!(blocked.object(bears).unwrap().tapped);
    let (s, giant, _) = build(false);
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(try_declare_blocks(&s, P1, &[(bears, giant)]).is_err());
}

/// With no creature able to block, the block may not be asked for at all.
fn to_declare_blockers_or_end(s: &GameState) -> GameState {
    advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
            || s.turn.step == Step::EndOfCombat
    })
}

/// "Instead of declaring blockers, divide them into piles assigned at
/// random" (an exception to rule 509.1): a creature blocks its pile's
/// attacker only if it could (509.1b), and any creature may be in a pile,
/// a tapped one too.
#[test]
fn blockers_in_piles_block_at_random_and_only_if_they_can() {
    let piles = CardDefinition::enchantment(OracleId::new("test-piles"), "Piles", "{0}")
        .with_ability(Ability::Static(StaticAbility::BlockersInRandomPiles));
    let creature = |name: &str, power| {
        CardDefinition::creature(OracleId::new(name), name, "{G}", &["Bear"], power, 2)
    };
    let mut blocked = [0, 0];
    for seed in 0..16 {
        let s = Scenario::new()
            .seed(seed)
            .step(Step::DeclareAttackers)
            .permanent(P0, piles.clone())
            .permanent(P0, creature("One", 1))
            .permanent(P0, creature("Two", 2))
            .permanent(P1, creature("Ready", 1))
            .permanent(P1, creature("Tapped", 1))
            .build();
        let one = s.find_on_battlefield_named(P0, "One").unwrap();
        let two = s.find_on_battlefield_named(P0, "Two").unwrap();
        let ready = s.find_on_battlefield_named(P1, "Ready").unwrap();
        let tapped = s.find_on_battlefield_named(P1, "Tapped").unwrap();
        let mut s = attack(&s, P0, &[one, two], P1);
        s.object_mut(tapped).unwrap().tapped = true;
        let s = advance_until(&s, |s| s.turn.step == Step::DeclareBlockers);
        assert!(matches!(
            &s.pending,
            Some(Decision::DivideBlockers { player: P1, attackers }) if *attackers == [one, two]
        ));
        let pile = |blocker, attacker| BlockDeclaration { blocker, attacker };
        let divide = |piles| {
            apply(
                &s,
                GameAction::declare_blockers(P1, piles).build(),
                &ApplyFlags::NONE,
            )
        };
        // A creature is in one pile only, and only the defender's own are.
        assert!(divide(vec![pile(ready, one), pile(ready, two)]).is_err());
        assert!(divide(vec![pile(one, two)]).is_err());
        let s = divide(vec![pile(ready, one), pile(tapped, two)]).unwrap();
        assert!(!s.object(tapped).unwrap().is_blocking());
        let on = &s.object(ready).unwrap().blocking;
        assert_eq!(on.len(), 1);
        blocked[usize::from(on[0] == two)] += 1;
    }
    assert!(blocked[0] > 0 && blocked[1] > 0, "{blocked:?}");
}

/// Rule 509.1c: "must be blocked if able, and must be blocked by two or more
/// creatures if able" is two requirements: with two creatures able to block
/// it both must, with only one that one must, and with none it isn't
/// blocked.
#[test]
fn rule_509_1c_must_be_blocked_by_two_or_more_creatures_if_able() {
    let must = |restriction| {
        Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction,
        })
    };
    let giant = CardDefinition::creature(
        OracleId::new("test-lure-giant"),
        "Test Giant",
        "{3}{G}",
        &["Giant"],
        2,
        7,
    )
    .with_ability(must(Restriction::must_be_blocked_if_able()))
    .with_ability(must(Restriction::MustBeBlockedByAtLeastIfAble(2)));
    let board = |blockers: &[OracleId]| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .permanent(P0, giant.clone())
            .battlefield(P1, blockers)
            .build();
        let giant = s.find_on_battlefield_named(P0, "Test Giant").unwrap();
        (to_blockers(&s, &[giant]), giant)
    };
    let (s, _) = board(&[]);
    assert!(s.pending.is_none() || declare(&s, &[]).is_ok());
    let (s, giant) = board(&[GRIZZLY_BEARS]);
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(declare(&s, &[]).is_err(), "the one creature must block it");
    assert!(declare(&s, &[(bears, giant)]).is_ok());
    let (s, giant) = board(&[GRIZZLY_BEARS, HILL_GIANT, BEAR_CUB]);
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let other = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert!(declare(&s, &[]).is_err());
    assert!(declare(&s, &[(bears, giant)]).is_err(), "two must block it");
    assert!(declare(&s, &[(bears, giant), (other, giant)]).is_ok());
}
