//! Bushido (rule 702.45), provoke (702.39) and soulshift (702.46), and the
//! limits on how many creatures attack or block (508.1c, 509.1b).

use crate::common::*;
use mtg_engine::*;

fn creature(name: &str, abilities: Vec<Ability>) -> CardDefinition {
    let card = CardDefinition::creature(
        OracleId::new(format!("test-{name}")),
        name,
        "{1}",
        &["Spirit"],
        2,
        2,
    );
    abilities
        .into_iter()
        .fold(card, CardDefinition::with_ability)
}

fn named(s: &GameState, p: PlayerId, name: &str) -> ObjectId {
    s.find_on_battlefield_named(p, name).unwrap()
}

/// Rules 702.45a-b / 509.3c: each instance triggers once, as the creature
/// becomes blocked by two creatures or as it blocks.
#[test]
fn rule_702_45_bushido_triggers_when_it_blocks_or_becomes_blocked() {
    let samurai = || creature("Samurai", vec![Ability::bushido(1), Ability::bushido(2)]);
    let s = Scenario::new()
        .permanent(P0, samurai())
        .permanent(P1, samurai())
        .permanent(P1, creature("Other", vec![]))
        .build();
    let (mine, theirs) = (named(&s, P0, "Samurai"), named(&s, P1, "Samurai"));
    let other = named(&s, P1, "Other");
    let s = to_declare_blockers(&attack(&to_declare_attackers(&s), P0, &[mine], P1));
    let s = try_declare_blocks(&s, P1, &[(theirs, mine), (other, mine)]).unwrap();
    assert_eq!(s.stack.len(), 4);
    let s = resolve_stack(&s);
    assert_eq!((s.power(mine), s.toughness(mine)), (Some(5), Some(5)));
    assert_eq!(s.power(theirs), Some(5));
}

/// Rule 702.39b: each instance of provoke triggers separately, and may
/// target different creatures; 509.1c: both must block it.
#[test]
fn rule_702_39_provoke_twice() {
    let s = Scenario::new()
        .permanent(
            P0,
            creature("Bully", vec![Ability::provoke(), Ability::provoke()]),
        )
        .permanent(P1, creature("One", vec![]))
        .permanent(P1, creature("Two", vec![]))
        .build();
    let bully = named(&s, P0, "Bully");
    let (one, two) = (named(&s, P1, "One"), named(&s, P1, "Two"));
    let s = attack(&to_declare_attackers(&s), P0, &[bully], P1);
    let s = choose_targets(&s, P0, vec![Target::Object(one)]);
    let s = choose_targets(&s, P0, vec![Target::Object(two)]);
    let s = option(&resolve_top(&s), P0, 1);
    let s = option(&resolve_top(&s), P0, 1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(one, bully)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(one, bully), (two, bully)]).is_ok());
}

/// Rules 702.46a / 603.10a: soulshift X counts the permanents as they were
/// right before it left the battlefield, itself included.
#[test]
fn rule_702_46_soulshift_x_looks_back() {
    let spirits = Amount::Aggregate {
        over: Objects::Matching(ObjectFilter::creature().you_control()),
        what: Aggregate::Count,
    };
    let doom = CardDefinition::instant(OracleId::new("test-doom"), "Doom", "{0}").spell(
        vec![],
        Effect::Destroy(Objects::Matching(ObjectFilter::creature())),
    );
    let s = Scenario::new()
        .permanent(P0, creature("Tree", vec![Ability::soulshift_x(spirits)]))
        .permanent(P0, creature("Leaf", vec![]))
        .permanent(P1, creature("Theirs", vec![]))
        .card_in_hand(P0, doom)
        .build();
    let doom = s.find_in_hand_named(P0, "Doom").unwrap();
    let s = resolve_top(&cast_from(&s, P0, doom, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.pending_triggers.len(), 1);
    assert_eq!(s.pending_triggers[0].x, 2);
    let leaf = *s
        .player(P0)
        .graveyard
        .iter()
        .find(|id| s.object(**id).unwrap().card.name == "Leaf")
        .unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(leaf)]));
    assert_eq!(option(&s, P0, 1).player(P0).hand.len(), 1);
}

/// Rule 508.1d: with a limit on attackers, as many creatures that must
/// attack do as it allows, however many there are.
#[test]
fn rule_508_1d_requirements_under_a_limit() {
    let limit = Ability::Static(StaticAbility::MaxAttackersEachCombat {
        n: 2,
        defending: None,
    });
    let rager = || {
        creature(
            "Rager",
            vec![Ability::Static(StaticAbility::Restriction {
                filter: ObjectFilter::attached_self(),
                restriction: Restriction::AttacksEachCombatIfAble,
            })],
        )
    };
    let mut scenario = Scenario::new().permanent(P1, creature("Warden", vec![limit]));
    for _ in 0..25 {
        scenario = scenario.permanent(P0, rager());
    }
    let s = to_declare_attackers(&scenario.build());
    let all = s.creatures_controlled_by(P0);
    assert!(try_declare_attack(&s, P0, &[], P1).is_err());
    assert!(try_declare_attack(&s, P0, &all[..1], P1).is_err());
    assert!(try_declare_attack(&s, P0, &all[..2], P1).is_ok());
    assert!(try_declare_attack(&s, P0, &all[..3], P1).is_err());
}

/// Rules 509.1c / 702.39b: each effect telling a creature to block is a
/// requirement of its own: provoked twice by one attacker and once by
/// another, it must block the first.
#[test]
fn rule_509_1c_two_provokes_outweigh_one() {
    let s = Scenario::new()
        .permanent(
            P0,
            creature("Bully", vec![Ability::provoke(), Ability::provoke()]),
        )
        .permanent(P0, creature("Tease", vec![Ability::provoke()]))
        .permanent(P1, creature("One", vec![]))
        .build();
    let (bully, tease) = (named(&s, P0, "Bully"), named(&s, P0, "Tease"));
    let one = named(&s, P1, "One");
    let mut s = attack(&to_declare_attackers(&s), P0, &[bully, tease], P1);
    while matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        s = choose_targets(&s, P0, vec![Target::Object(one)]);
    }
    for _ in 0..3 {
        s = option(&resolve_top(&s), P0, 1);
    }
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(one, tease)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(one, bully)]).is_ok());
}

/// Rule 508.1d: each effect saying a creature attacks if able is a
/// requirement of its own: when only one creature can attack, it's the one
/// two effects tell to.
#[test]
fn rule_508_1d_two_requirements_outweigh_one() {
    let must = |filter: ObjectFilter| {
        Ability::Static(StaticAbility::Restriction {
            filter,
            restriction: Restriction::AttacksEachCombatIfAble,
        })
    };
    let limit = Ability::Static(StaticAbility::MaxAttackersEachCombat {
        n: 1,
        defending: None,
    });
    let s = Scenario::new()
        .permanent(
            P1,
            creature(
                "Goad",
                vec![limit, must(ObjectFilter::creature().opponent_controls())],
            ),
        )
        .permanent(
            P0,
            creature("Ronin", vec![must(ObjectFilter::attached_self())]),
        )
        .permanent(P0, creature("Other", vec![]))
        .build();
    let (ronin, other) = (named(&s, P0, "Ronin"), named(&s, P0, "Other"));
    let s = to_declare_attackers(&s);
    assert!(try_declare_attack(&s, P0, &[other], P1).is_err());
    assert!(try_declare_attack(&s, P0, &[ronin], P1).is_ok());
}

/// Rules 702.39a / 508.5 / 608.2h: provoke still untaps its target when the
/// creature that attacked has left the battlefield.
#[test]
fn rule_702_39_provoke_after_the_attacker_left() {
    let doom = CardDefinition::instant(OracleId::new("test-doom"), "Doom", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::Destroy(Objects::Target(0)),
    );
    let s = Scenario::new()
        .permanent(P0, creature("Bully", vec![Ability::provoke()]))
        .permanent(P1, creature("One", vec![]))
        .card_in_hand(P0, doom)
        .build();
    let (bully, one) = (named(&s, P0, "Bully"), named(&s, P1, "One"));
    let mut s = attack(&to_declare_attackers(&s), P0, &[bully], P1);
    s = choose_targets(&s, P0, vec![Target::Object(one)]);
    s.object_mut(one).unwrap().tapped = true;
    let doom = s.find_in_hand_named(P0, "Doom").unwrap();
    let s = cast_from(
        &s,
        P0,
        doom,
        vec![Target::Object(bully)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = option(&resolve_top(&resolve_top(&s)), P0, 1);
    assert!(!s.object(one).unwrap().tapped);
}

/// Rules 702.45a / 613.4c: points of bushido count abilities gained from
/// other effects, and none once the creature has lost its abilities.
#[test]
fn rule_702_45_points_of_bushido_gained_and_lost() {
    let points = || Amount::Quantity {
        of: Objects::Affected,
        what: Quantity::TotalBushido,
    };
    let general = creature(
        "General",
        vec![Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::creature().you_control().other(),
            power: points(),
            toughness: points(),
        })],
    );
    let dojo = creature(
        "Dojo",
        vec![Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::creature().you_control(),
            ability: Box::new(Ability::bushido(2)),
        })],
    );
    let humble = CardDefinition::instant(OracleId::new("test-humble"), "Humble", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::until_end_of_turn(
            Objects::Target(0),
            ContinuousEffectKind::Characteristics(CharacteristicChanges {
                lose_all_abilities: true,
                ..Default::default()
            }),
        ),
    );
    let s = Scenario::new()
        .permanent(P0, general)
        .permanent(P0, dojo)
        .permanent(P0, creature("Samurai", vec![Ability::bushido(1)]))
        .card_in_hand(P0, humble)
        .build();
    let samurai = named(&s, P0, "Samurai");
    assert_eq!((s.power(samurai), s.toughness(samurai)), (Some(5), Some(5)));
    let humble = s.find_in_hand_named(P0, "Humble").unwrap();
    let to = vec![Target::Object(samurai)];
    let s = resolve_top(&cast_from(&s, P0, humble, to, Payment::from_pool()).unwrap());
    assert_eq!(s.power(samurai), Some(2));
}

/// Rules 603.10a / 704.3: soulshift X counts the permanents that died in the
/// same check of state-based actions.
#[test]
fn rule_702_46_soulshift_x_in_a_state_based_death() {
    let spirits = Amount::Aggregate {
        over: Objects::Matching(ObjectFilter::creature().you_control()),
        what: Aggregate::Count,
    };
    let quake = CardDefinition::instant(OracleId::new("test-quake"), "Quake", "{0}").spell(
        vec![],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Each(ObjectFilter::creature()),
            amount: Amount::Fixed(2),
        },
    );
    let s = Scenario::new()
        .permanent(P0, creature("Leaf", vec![]))
        .permanent(P0, creature("Tree", vec![Ability::soulshift_x(spirits)]))
        .permanent(P0, creature("Twig", vec![]))
        .card_in_hand(P0, quake)
        .build();
    let quake = s.find_in_hand_named(P0, "Quake").unwrap();
    let s = resolve_top(&cast_from(&s, P0, quake, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.pending_triggers[0].x, 3);
}

/// Rules 509.3a-d / 506.4: blockers whose blocks an effect exchanges block
/// anew ("whenever this creature blocks" triggers again), while attackers
/// that were already blocked don't become blocked.
#[test]
fn exchanged_blockers_block_anew() {
    let path = CardDefinition::instant(OracleId::new("test-path"), "Path", "{0}").spell(
        vec![TargetSpec::creature(), TargetSpec::creature()],
        Effect::ExchangeBlocks(Objects::EachTarget),
    );
    let board = || {
        Scenario::new()
            .permanent(P0, creature("One", vec![Ability::bushido(1)]))
            .permanent(P0, creature("Two", vec![]))
            .permanent(P1, creature("Left", vec![Ability::bushido(1)]))
            .permanent(P1, creature("Right", vec![]))
            .card_in_hand(P0, path.clone())
            .card_in_hand(
                P0,
                CardDefinition::instant(OracleId::new("test-doom"), "Doom", "{0}").spell(
                    vec![TargetSpec::creature()],
                    Effect::Destroy(Objects::Target(0)),
                ),
            )
            .build()
    };
    let s = board();
    let [one, two] = ["One", "Two"].map(|n| named(&s, P0, n));
    let [left, right] = ["Left", "Right"].map(|n| named(&s, P1, n));
    let s = to_declare_blockers(&attack(&to_declare_attackers(&s), P0, &[one, two], P1));
    let s = resolve_stack(&try_declare_blocks(&s, P1, &[(left, one), (right, two)]).unwrap());
    assert_eq!((s.power(one), s.power(left)), (Some(3), Some(3)));
    let spell = |s: &GameState, name: &str, to: &[ObjectId]| {
        let card = s.find_in_hand_named(P0, name).unwrap();
        let to = to.iter().map(|id| Target::Object(*id)).collect();
        resolve_top(&cast_from(s, P0, card, to, Payment::from_pool()).unwrap())
    };
    let swapped = resolve_stack(&spell(&s, "Path", &[left, right]));
    assert_eq!(swapped.object(left).unwrap().blocking, [two]);
    assert_eq!(
        (swapped.power(one), swapped.power(left)),
        (Some(3), Some(4))
    );

    // Sorrow's Path's ruling: what Left was blocking has left combat, so
    // Right leaves combat and blocks nothing; Left blocks Two.
    let s = spell(&spell(&s, "Doom", &[one]), "Path", &[left, right]);
    assert_eq!(s.object(left).unwrap().blocking, [two]);
    assert!(!s.object(right).unwrap().is_blocking());
    let s = resolve_stack(&s);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert!(s.object(right).is_some_and(|o| o.is_on_battlefield()));
    assert_eq!(s.player(P1).life, 20, "Two stayed blocked");
}

/// Rule 603.10a: soulshift X counts the permanents as they were before any
/// of those that left together did, the one that made them Spirits
/// included, whether they left too or stayed.
#[test]
fn rule_702_46_soulshift_x_counts_types_as_they_were() {
    let spirits = Amount::Aggregate {
        over: Objects::Matching(ObjectFilter::creature().subtype("Ghost").you_control()),
        what: Aggregate::Count,
    };
    let lord = CardDefinition::artifact(OracleId::new("test-lord"), "Lord", "{1}").with_ability(
        Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::creature().you_control(),
            changes: CharacteristicChanges {
                add_subtypes: vec!["Ghost".into()],
                ..Default::default()
            },
        }),
    );
    let stays = creature("Stays", vec![Ability::Keyword(Keyword::Indestructible)]);
    let doom = CardDefinition::instant(OracleId::new("test-doom"), "Doom", "{0}").spell(
        vec![],
        Effect::Destroy(Objects::Matching(ObjectFilter::permanent())),
    );
    let s = Scenario::new()
        .permanent(P0, lord)
        .permanent(P0, creature("Leaf", vec![]))
        .permanent(P0, creature("Tree", vec![Ability::soulshift_x(spirits)]))
        .permanent(P0, stays)
        .card_in_hand(P0, doom)
        .build();
    let doom = s.find_in_hand_named(P0, "Doom").unwrap();
    let s = resolve_top(&cast_from(&s, P0, doom, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.pending_triggers[0].x, 3);
}
