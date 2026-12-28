//! Casting spells: cost increases and reductions making up the total cost
//! (rule 601.2f), and spells that may be cast only at certain times with
//! respect to combat (506.8, 604.6).

use crate::cards::ids::*;

use crate::common::*;

use mtg_engine::*;

#[test]
fn thalia_makes_noncreature_spells_cost_one_more_for_everyone() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .battlefield(P1, &[THALIA_GUARDIAN_OF_THRABEN])
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let err = try_cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert!(matches!(err, Err(InvalidAction::CannotPayCost { .. })));
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 2)
        .battlefield(P1, &[THALIA_GUARDIAN_OF_THRABEN])
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert!(s.player(P0).mana_pool.is_empty(), "{{R}} plus {{1}}");
}

#[test]
fn thalia_doesnt_tax_creature_spells() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 2)
        .battlefield(P0, &[THALIA_GUARDIAN_OF_THRABEN])
        .hand(P0, &[BEAR_CUB])
        .build();
    assert!(try_cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()).is_ok());
}

#[test]
fn a_reduction_can_pay_for_an_increase() {
    // Rule 601.2f: the mana cost plus increases minus reductions: Thalia's
    // {1} more and Archmage of Runes' {1} less cancel out.
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .battlefield(P0, &[ARCHMAGE_OF_RUNES])
        .battlefield(P1, &[THALIA_GUARDIAN_OF_THRABEN])
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    assert!(
        try_cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_ok()
    );
}

#[test]
fn panic_only_during_combat_before_blockers() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .mana(P0, ManaType::Red, 1)
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[PANIC])
        .library(P0, &[FOREST, FOREST])
        .library(P1, &[FOREST, FOREST])
        .build();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let mine = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();

    // Not in a main phase.
    let main = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[PANIC])
        .build();
    let target = main.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(
        try_cast(
            &main,
            P0,
            &PANIC,
            vec![Target::Object(target)],
            Payment::from_pool()
        )
        .is_err()
    );

    // Rule 506.8b: in the declare attackers step, blockers aren't declared yet.
    let s = attack(&s, P0, &[mine], P1);
    let s = resolve_top(&cast(
        &s,
        P0,
        &PANIC,
        vec![Target::Object(theirs)],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(block_rejected(&s, theirs, mine), "it can't block this turn");

    // The delayed draw happens at the next turn's upkeep, for Panic's caster.
    let hand = s.player(P0).hand.len();
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), hand + 1);
}

fn block_rejected(s: &GameState, blocker: ObjectId, attacker: ObjectId) -> bool {
    apply(
        s,
        GameAction::declare_blockers(P1, vec![BlockDeclaration { blocker, attacker }]).build(),
        &ApplyFlags::NONE,
    )
    .is_err()
}

#[test]
fn void_winnower_judges_x_spells_by_the_chosen_x() {
    // Rule 601.3a: Wildwood Scourge ({X}{G}) may be cast with X chosen to
    // make its mana value odd.
    let s = Scenario::new()
        .mana(P1, ManaType::Green, 3)
        .battlefield(P0, &[VOID_WINNOWER])
        .hand(P1, &[WILDWOOD_SCOURGE])
        .active_player(P1)
        .build();
    let card = s.find_in_hand(P1, &WILDWOOD_SCOURGE).unwrap();
    let with_x = |x: u32| {
        apply(
            &s,
            GameAction::cast(P1, card).x(x).build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(with_x(1).is_err(), "mana value 2");
    assert!(with_x(2).is_ok(), "mana value 3");
}

#[test]
fn silver_scrutiny_has_flash_only_with_x_three_or_less() {
    // Rule 601.3d.
    let s = Scenario::new()
        .step(Step::End)
        .mana(P1, ManaType::Blue, 6)
        .hand(P1, &[SILVER_SCRUTINY])
        .library(P1, &[FOREST, FOREST, FOREST, FOREST])
        .build();
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    let card = s.find_in_hand(P1, &SILVER_SCRUTINY).unwrap();
    let with_x = |x: u32| {
        apply(
            &s,
            GameAction::cast(P1, card).x(x).build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(with_x(4).is_err());
    let s = resolve_top(&with_x(3).unwrap());
    assert_eq!(s.player(P1).hand.len(), 3);
}

/// Rules 601.3c / 118.8b: "you may cast this spell as though it had flash
/// if you behold a Dragon as an additional cost": a sorcery with that
/// optional additional cost and `FlashIf(AdditionalCostPaid)` may begin to
/// be cast at instant speed when the payment declares the cost (judged
/// with the payment as proposed), and not otherwise.
#[test]
fn flash_if_a_non_mana_additional_cost_is_paid() {
    let id = OracleId::new("test-flash-if-beheld");
    let exhale = CardDefinition::sorcery(id, "Test Exhale", "{R}")
        .with_ability(Ability::OptionalAdditionalCost(Cost::Behold {
            filter: ObjectFilter::in_zone(FilterZone::Any).subtype("Dragon"),
            count: 1,
            exile: false,
        }))
        .with_ability(Ability::FlashIf(Condition::AdditionalCostPaid))
        .spell(vec![], Effect::gain_life(2));
    let s = Scenario::new()
        .battlefield(P0, &[SHIVAN_DRAGON, BEAR_CUB])
        .card_in_hand(P0, exhale)
        .mana(P0, ManaType::Red, 1)
        .step(Step::Upkeep)
        .build();
    let card = s.find_in_hand_named(P0, "Test Exhale").unwrap();
    let dragon = s.find_on_battlefield(P0, &SHIVAN_DRAGON).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let paying = |beheld: ObjectId| Payment {
        additional: vec![AdditionalCost::OptionalCost, AdditionalCost::Behold(beheld)],
        ..Payment::from_pool()
    };
    assert_eq!(
        cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap_err(),
        InvalidAction::SorceryTiming
    );
    assert!(
        cast_from(&s, P0, card, vec![], paying(bear)).is_err(),
        "a Bear isn't a Dragon"
    );
    let s = resolve_top(&cast_from(&s, P0, card, vec![], paying(dragon)).unwrap());
    assert_eq!(s.player(P0).life, 22);
}

/// Rules 601.3d / 118.9: "you may cast this spell without paying its mana
/// cost and as though it had flash": the permission to cast it now is tied
/// to that alternative cost, judged with the payment as proposed (the
/// alternative cost declared, 601.2b): a cast declaring it may begin at
/// instant speed, one paying the mana cost may not.
#[test]
fn flash_if_an_alternative_cost_is_paid() {
    let id = OracleId::new("test-flash-if-free");
    let ambush = CardDefinition::sorcery(id, "Test Ambush", "{5}{R}")
        .with_ability(Ability::AlternativeCost {
            cost: ManaCost::default(),
            condition: None,
            additional: vec![],
            spend_only_mana_from: None,
        })
        .with_ability(Ability::FlashIf(Condition::AlternativeCostPaid(
            AlternativeCost::Printed,
        )))
        .spell(vec![], Effect::gain_life(2));
    let s = Scenario::new()
        .card_in_hand(P0, ambush)
        .mana(P0, ManaType::Red, 6)
        .step(Step::Upkeep)
        .build();
    let card = s.find_in_hand_named(P0, "Test Ambush").unwrap();
    assert_eq!(
        cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap_err(),
        InvalidAction::SorceryTiming,
        "paying its mana cost: no flash"
    );
    let free = Payment {
        alternative: Some(AlternativeCost::Printed),
        ..Payment::default()
    };
    let s = resolve_top(&cast_from(&s, P0, card, vec![], free).unwrap());
    assert_eq!(s.player(P0).life, 22);
}

#[test]
fn norwood_priestess_only_before_attackers_are_declared() {
    // Rule 506.8a: during your turn, before the declare attackers step.
    let s = Scenario::new()
        .battlefield(P0, &[NORWOOD_PRIESTESS])
        .hand(P0, &[BEAR_CUB])
        .build();
    let priestess = s.find_on_battlefield(P0, &NORWOOD_PRIESTESS).unwrap();
    let bear = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let s1 = resolve_top(&activate(&s, P0, priestess, 0, vec![], Payment::from_pool()).unwrap());
    let s1 = choose(&s1, P0, vec![bear]);
    assert!(s1.find_on_battlefield(P0, &BEAR_CUB).is_some());

    // After attackers were declared (in the postcombat main phase), no.
    let later = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert!(activate(&later, P0, priestess, 0, vec![], Payment::from_pool()).is_err());
}

#[test]
fn tezzeret_gives_creature_spells_affinity_for_artifacts() {
    // Rule 610.5: Bear Cub ({1}{G}) gains affinity as it's cast; with two
    // artifacts it costs {G}.
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 1)
        .battlefield(
            P0,
            &[TEZZERET_MASTER_OF_THE_BRIDGE, HEIRLOOM_EPIC, MIMIC_VAT],
        )
        .hand(P0, &[BEAR_CUB])
        .build();
    assert!(try_cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()).is_ok());
    let without = Scenario::new()
        .mana(P0, ManaType::Green, 1)
        .battlefield(P0, &[HEIRLOOM_EPIC, MIMIC_VAT])
        .hand(P0, &[BEAR_CUB])
        .build();
    assert!(try_cast(&without, P0, &BEAR_CUB, vec![], Payment::from_pool()).is_err());
}

#[test]
fn heirloom_epic_taps_creatures_to_pay_its_activation_cost() {
    // Rule 602.1e: two creatures pay two of its {4}.
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 2)
        .battlefield(P0, &[HEIRLOOM_EPIC, BEAR_CUB, SAVANNAH_LIONS])
        .library(P0, &[FOREST])
        .build();
    let epic = s.find_on_battlefield(P0, &HEIRLOOM_EPIC).unwrap();
    let creatures = vec![
        s.find_on_battlefield(P0, &BEAR_CUB).unwrap(),
        s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap(),
    ];
    assert!(activate(&s, P0, epic, 0, vec![], Payment::from_pool()).is_err());
    let payment = Payment {
        additional: vec![AdditionalCost::Tap(creatures.clone())],
        ..Payment::from_pool()
    };
    let s = resolve_top(&activate(&s, P0, epic, 0, vec![], payment).unwrap());
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(creatures.iter().all(|c| s.object(*c).unwrap().tapped));
}

/// "Any player may cast creature spells with mana value 3 or less without
/// paying their mana costs and as though they had flash" (Aluren).
fn aluren_like() -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("test-free-flash"), "Free Flash", "{0}").with_ability(
        Ability::Static(
            StaticAbility::cast_without_paying_mana_cost_as_though_flash(
                ObjectFilter::spell()
                    .with_type(CardType::Creature)
                    .max_mana_value(3),
                Who::Any,
            ),
        ),
    )
}

/// Rules 601.3c / 118.9: a permission to cast spells without paying their
/// mana costs and as though they had flash gives flash only to a spell
/// cast that way (Aluren's rulings: paying the mana cost, the spell is cast
/// normally), and only to a spell with the quality, judged as proposed
/// (601.3b: X is 0 without paying the mana cost).
#[test]
fn flash_only_when_cast_without_paying_the_mana_cost() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::Upkeep)
        .permanent(P1, aluren_like())
        .hand(P0, &[GRIZZLY_BEARS, HILL_GIANT, WILDWOOD_SCOURGE])
        .mana(P0, ManaType::Green, 4)
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_in_hand(P0, &HILL_GIANT).unwrap();
    let scourge = s.find_in_hand(P0, &WILDWOOD_SCOURGE).unwrap();
    assert!(
        cast_from(&s, P0, bears, vec![], Payment::from_pool()).is_err(),
        "paying the mana cost: no flash"
    );
    let cast = cast_from(&s, P0, bears, vec![], free()).expect("free, as though it had flash");
    assert_eq!(cast.player(P0).mana_pool.total(), 8, "nothing paid");
    assert!(
        cast_from(&s, P0, giant, vec![], free()).is_err(),
        "mana value 4"
    );
    let x = |x: u32| {
        apply(
            &s,
            GameAction::cast(P0, scourge).x(x).payment(free()).build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(x(0).is_ok(), "X is 0");
}

/// Rule 700.6: historic means legendary, artifact or Saga: The Eighth
/// Doctor lets its controller cast an artifact from the graveyard, not a
/// plain creature.
#[test]
fn historic_is_legendary_artifact_or_saga() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_EIGHTH_DOCTOR])
        .graveyard(P0, &[SAVANNAH_LIONS, BASILISK_COLLAR])
        .mana(P0, ManaType::White, 2)
        .build();
    let lions = s.find_in_graveyard(P0, &SAVANNAH_LIONS).unwrap();
    let collar = s.find_in_graveyard(P0, &BASILISK_COLLAR).unwrap();
    assert!(cast_from(&s, P0, lions, vec![], Payment::from_pool()).is_err());
    assert!(cast_from(&s, P0, collar, vec![], Payment::from_pool()).is_ok());
}

/// Rules 611.3d / 400.7b: The Eighth Doctor lets its controller cast a
/// historic permanent spell from their graveyard once each turn; the spell
/// gains "if this permanent would leave the battlefield, exile it instead",
/// which the permanent keeps (no duration stated: the rest of the game).
#[test]
fn a_permission_that_grants_a_battlefield_ability_lasts() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_EIGHTH_DOCTOR])
        .graveyard(P0, &[KELLAN_PLANAR_TRAILBLAZER, BASILISK_COLLAR])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 3)
        .build();
    let kellan = s.find_in_graveyard(P0, &KELLAN_PLANAR_TRAILBLAZER).unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            kellan,
            vec![],
            Payment::from_pool().with_pool(vec![0]),
        )
        .unwrap(),
    );
    let kellan = s
        .find_on_battlefield(P0, &KELLAN_PLANAR_TRAILBLAZER)
        .unwrap();
    // Once each turn: the Collar can't follow.
    let collar = s.find_in_graveyard(P0, &BASILISK_COLLAR).unwrap();
    assert!(
        cast_from(
            &s,
            P0,
            collar,
            vec![],
            Payment::from_pool().with_pool(vec![0])
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(kellan)],
        Payment::from_pool(),
    ));
    assert!(
        s.find_in_graveyard(P0, &KELLAN_PLANAR_TRAILBLAZER)
            .is_none()
    );
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.name == "Kellan, Planar Trailblazer")
    );
}

/// "Once during each of your turns, you may cast an instant or sorcery
/// spell from your hand without paying its mana cost."
fn free_spell_once_each_turn() -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("test-free-spell"), "Free Spell", "{0}").with_ability(
        Ability::Static(StaticAbility::MayPlay {
            exiled_instead_of_graveyard: false,
            filter: ObjectFilter::card_in_hand()
                .any_type(&[CardType::Instant, CardType::Sorcery])
                .you_control(),
            cast_only: true,
            free: true,
            once_per_type: false,
            condition: Some(Condition::All(vec![
                Condition::YourTurn,
                Condition::PermissionUnusedThisTurn,
            ])),
            additional_costs: vec![],
            life_for_mana_value: false,
        }),
    )
}

fn free() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::WithoutPayingManaCost),
        ..Payment::default()
    }
}

#[test]
fn a_spell_cast_the_usual_way_doesnt_use_a_permission_to_cast_it_free() {
    // Rule 601.3: the static permission is used only by a spell it let be
    // cast; a Lightning Bolt paid for from hand leaves the free cast.
    let s = Scenario::new()
        .permanent(P0, free_spell_once_each_turn())
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 17);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        free(),
    ));
    assert_eq!(s.player(P1).life, 14);
}

#[test]
fn a_permission_to_cast_free_once_each_turn_is_used_by_the_free_cast() {
    let s = Scenario::new()
        .permanent(P0, free_spell_once_each_turn())
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        free(),
    ));
    assert_eq!(s.player(P1).life, 17);
    assert!(try_cast(&s, P0, &LIGHTNING_BOLT, vec![Target::Player(P1)], free()).is_err());
}

/// Rules 506.8d-e: "cast this spell only before the combat damage step":
/// until blockers are declared in the turn's first combat; not in its
/// damage step, after it, or in a later combat; a combat without attackers
/// ends its window with its declare attackers step.
#[test]
fn cast_only_before_the_combat_damage_step() {
    let rush = || {
        CardDefinition::instant(OracleId::new("test-rush"), "Test Rush", "{0}")
            .with_ability(Ability::CastOnly(Condition::BeforeCombatDamageStep))
            .spell(vec![], Effect::gain_life(1))
    };
    let horn = CardDefinition::artifact(OracleId::new("test-horn"), "Test Horn", "{0}")
        .with_ability(Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{0}").unwrap())],
            vec![],
            Effect::additional_combat_and_main_phase(),
        ));
    let can_cast = |s: &GameState| {
        let card = s.find_in_hand_named(P0, "Test Rush").unwrap();
        cast_from(s, P0, card, vec![], Payment::default()).is_ok()
    };
    let at = |step: Step| {
        Scenario::new()
            .step(step)
            .card_in_hand(P0, rush())
            .library(P0, &[PLAINS; 5])
            .library(P1, &[PLAINS; 5])
            .build()
    };
    assert!(can_cast(&at(Step::PrecombatMain)));
    let blockers = act(
        &at(Step::DeclareBlockers),
        GameAction::declare_blockers(P1, vec![]).build(),
    );
    assert!(can_cast(&blockers));
    assert!(!can_cast(&at(Step::CombatDamage)));
    assert!(!can_cast(&at(Step::PostcombatMain)));
    let s = Scenario::new()
        .card_in_hand(P0, rush())
        .permanent(P0, horn)
        .library(P0, &[PLAINS; 5])
        .library(P1, &[PLAINS; 5])
        .build();
    let horn = s.find_on_battlefield_named(P0, "Test Horn").unwrap();
    let s = resolve_top(&activate(&s, P0, horn, 0, vec![], Payment::default()).unwrap());
    let s = advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat);
    assert!(can_cast(&s), "the first combat");
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert!(!can_cast(&s), "no attackers: the window closed");
    let s = advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat);
    assert!(!can_cast(&s), "a later combat");
}

/// Rules 601.2c / 601.2f: "costs {1} more for each target beyond the
/// first": the increase is determined with the targets chosen, and the
/// number of targets stays what was chosen when one becomes illegal.
#[test]
fn a_cost_increase_per_target_and_the_number_of_targets() {
    let spell = CardDefinition::sorcery(OracleId::new("test-volley"), "Volley", "{0}")
        .with_ability(Ability::CostsMoreBy(Amount::Plus(
            Box::new(Amount::TargetsChosen),
            -1,
        )))
        .spell(
            vec![TargetSpec::player().any_number()],
            Effect::LoseLife {
                player: PlayerRef::Controller,
                amount: Amount::TargetsChosen,
            },
        );
    let s = Scenario::new()
        .card_in_hand(P0, spell)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let card = s.find_in_hand_named(P0, "Volley").unwrap();
    let both = vec![Target::Player(P0), Target::Player(P1)];
    let s = cast_from(&s, P0, card, both, Payment::from_pool()).unwrap();
    assert_eq!(
        s.player(P0).mana_pool.total(),
        0,
        "{{1}} for the second target"
    );
    assert_eq!(resolve_top(&s).player(P0).life, 18);
}

/// Rules 601.2f / 118.8 / 119.4: "spells your opponents cast that target
/// this creature cost an additional N life": part of the total cost, so a
/// player without the life can't cast the spell; its controller's own
/// spells don't pay it.
#[test]
fn an_additional_life_cost_for_spells_targeting_a_permanent() {
    let warded = CardDefinition::creature(OracleId::new("test-warded"), "Warded", "{0}", &[], 1, 1)
        .with_ability(Ability::Static(StaticAbility::TargetingThisCostsLife {
            casters: Who::Opponent,
            life: 2,
        }));
    let spell = CardDefinition::instant(OracleId::new("test-zap"), "Zap", "{0}")
        .spell(vec![TargetSpec::creature()], Effect::damage(1, 0));
    let s = Scenario::new()
        .permanent(P0, warded)
        .card_in_hand(P0, spell.clone())
        .build();
    let warded = s.find_on_battlefield_named(P0, "Warded").unwrap();
    let zap = s.find_in_hand_named(P0, "Zap").unwrap();
    let mine = cast_from(
        &s,
        P0,
        zap,
        vec![Target::Object(warded)],
        Payment::from_pool(),
    )
    .unwrap();
    assert_eq!(mine.player(P0).life, 20, "not an opponent's spell");
    let s = Scenario::new()
        .card_in_hand(P1, spell)
        .active_player(P1)
        .life(P1, 1)
        .build();
    let s = Scenario::new()
        .permanent(
            P0,
            CardDefinition::creature(OracleId::new("test-warded"), "Warded", "{0}", &[], 1, 1)
                .with_ability(Ability::Static(StaticAbility::TargetingThisCostsLife {
                    casters: Who::Opponent,
                    life: 2,
                })),
        )
        .add_to(&s);
    let warded = s.find_on_battlefield_named(P0, "Warded").unwrap();
    let zap = s.find_in_hand_named(P1, "Zap").unwrap();
    assert!(
        cast_from(
            &s,
            P1,
            zap,
            vec![Target::Object(warded)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Rules 611.2f / 601.3: "the next sorcery spell you cast this turn can be
/// cast as though it had flash": a permission used up by that spell; every
/// such effect applies to the same next spell.
#[test]
fn the_next_spell_may_be_cast_as_though_it_had_flash() {
    let sorcery = || {
        CardDefinition::sorcery(OracleId::new("test-slow"), "Slow", "{0}")
            .spell(vec![], Effect::gain_life(1))
    };
    let flash = CardDefinition::instant(OracleId::new("test-hasten"), "Hasten", "{0}").spell(
        vec![],
        Effect::NextSpellThisTurn {
            spells: ObjectFilter::spell().with_type(CardType::Sorcery),
            ability: Box::new(Ability::Static(StaticAbility::CastAsThoughFlash {
                spells: ObjectFilter::spell().with_type(CardType::Sorcery),
            })),
        },
    );
    let s = Scenario::new()
        .active_player(P1)
        .card_in_hand(P0, flash.clone())
        .card_in_hand(P0, flash)
        .card_in_hand(P0, sorcery())
        .card_in_hand(P0, sorcery())
        .build();
    let s = act(&s, GameAction::pass(P1));
    let slow = s.find_in_hand_named(P0, "Slow").unwrap();
    assert!(cast_from(&s, P0, slow, vec![], Payment::from_pool()).is_err());
    let hasten = |s: &GameState| {
        let id = s.find_in_hand_named(P0, "Hasten").unwrap();
        let s = resolve_top(&cast_from(s, P0, id, vec![], Payment::from_pool()).unwrap());
        act(&s, GameAction::pass(P1))
    };
    let s = hasten(&hasten(&s));
    let slow = s.find_in_hand_named(P0, "Slow").unwrap();
    let s = resolve_top(&cast_from(&s, P0, slow, vec![], Payment::from_pool()).unwrap());
    assert!(s.next_spell_effects.is_empty(), "both used up by one spell");
    let s = act(&s, GameAction::pass(P1));
    let slow = s.find_in_hand_named(P0, "Slow").unwrap();
    assert!(cast_from(&s, P0, slow, vec![], Payment::from_pool()).is_err());
}

/// Rule 601.2i: "you gain 5 life instead if you controlled a creature as
/// you cast this spell" is judged as the spell becomes cast: the creature
/// dying in response doesn't change it, and one arriving later doesn't
/// either.
#[test]
fn a_condition_judged_as_the_spell_was_cast() {
    let card = || {
        CardDefinition::instant(OracleId::new("test-as-cast"), "As Cast", "{0}").spell(
            vec![],
            Effect::if_else(
                Condition::WhenCast(Box::new(Condition::AmountAtLeast {
                    amount: Amount::Aggregate {
                        over: Objects::Matching(ObjectFilter::creature().you_control()),
                        what: Aggregate::Count,
                    },
                    n: 1,
                })),
                Effect::gain_life(5),
                Effect::gain_life(1),
            ),
        )
    };
    // A creature as it's cast, gone before it resolves: 5.
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .card_in_hand(P0, card())
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let spell = s.find_in_hand_named(P0, "As Cast").unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast_from(&s, P0, spell, vec![], Payment::from_pool()).unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert_eq!(resolve_top(&s).player(P0).life, 25);
    // No creature as it's cast: 1, whatever enters before it resolves.
    let s = Scenario::new()
        .card_in_hand(P0, card())
        .hand(P0, &[LLANOWAR_ELVES])
        .mana(P0, ManaType::Green, 1)
        .build();
    let spell = s.find_in_hand_named(P0, "As Cast").unwrap();
    let s = cast_from(&s, P0, spell, vec![], Payment::from_pool()).unwrap();
    assert!(
        s.object(s.stack[0].source_object())
            .unwrap()
            .held_as_cast
            .is_empty()
    );
    assert_eq!(resolve_top(&s).player(P0).life, 21);
}

/// Rules 601.2i / 608.2h: "you gain 1 life for each creature you
/// controlled as you cast this spell" is the number as the spell became
/// cast: a creature dying in response doesn't change it.
#[test]
fn an_amount_determined_as_the_spell_was_cast() {
    let card = || {
        CardDefinition::instant(
            OracleId::new("test-as-cast-amount"),
            "As Cast Amount",
            "{0}",
        )
        .spell(
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::WhenCast(Box::new(Amount::Aggregate {
                    over: Objects::Matching(ObjectFilter::creature().you_control()),
                    what: Aggregate::Count,
                })),
            },
        )
    };
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .card_in_hand(P0, card())
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let spell = s.find_in_hand_named(P0, "As Cast Amount").unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast_from(&s, P0, spell, vec![], Payment::from_pool()).unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert_eq!(resolve_top(&s).player(P0).life, 22, "two as it was cast");
    // No creature as it was cast: nothing.
    let s = Scenario::new().card_in_hand(P0, card()).build();
    let spell = s.find_in_hand_named(P0, "As Cast Amount").unwrap();
    let s = cast_from(&s, P0, spell, vec![], Payment::from_pool()).unwrap();
    assert_eq!(resolve_top(&s).player(P0).life, 20);
}

/// Rules 601.2b / 604.6: "X can't be greater than the number of players in
/// the game" is a "cast this spell only if" condition judged with the X
/// announced: with two players, X = 2 may be cast and X = 3 may not.
#[test]
fn a_cast_only_condition_reads_the_announced_x() {
    let players = Amount::CountPlayers {
        players: PlayerRef::EachPlayer,
        condition: Box::new(Condition::All(vec![])),
    };
    let way = CardDefinition::sorcery(OracleId::new("test-way"), "Test Way", "{X}")
        .with_ability(Ability::CastOnly(Condition::AmountAtLeast {
            amount: Amount::Minus(Box::new(players), Box::new(Amount::X)),
            n: 0,
        }))
        .spell(
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::X,
            },
        );
    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 3)
        .card_in_hand(P0, way)
        .build();
    let card = s.player(P0).hand[0];
    let with_x = |x: u32| {
        apply(
            &s,
            GameAction::cast(P0, card)
                .x(x)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(with_x(3).is_err(), "more than the number of players");
    let s = resolve_top(&with_x(2).unwrap());
    assert_eq!(s.player(P0).life, 22);
}

/// Rules 608.2h / 611.2c / 113.1b: "whenever you cast a spell, your
/// opponents can't cast spells with the same mana value as that spell until
/// your next turn": the mana value is fixed as the effect begins, and the
/// ability the opponents get stops their spells of that mana value only.
#[test]
fn a_cant_cast_ability_given_to_players_fixes_its_mana_value() {
    let breakthrough =
        CardDefinition::enchantment(OracleId::new("test-breakthrough"), "Breakthrough", "{0}")
            .with_ability(Ability::triggered(
                Trigger::you_cast(ObjectFilter::spell()),
                vec![],
                Effect::UntilYourNextTurn(Box::new(Effect::player_gets(
                    PlayerRef::EachOpponent,
                    StaticAbility::CantCast {
                        spells: ObjectFilter::spell().mana_value_amount(Amount::Quantity {
                            of: Objects::Triggering,
                            what: Quantity::ManaValue,
                        }),
                        casters: Who::You,
                    },
                ))),
            ));
    let s = Scenario::new()
        .permanent(P0, breakthrough)
        .mana(P0, ManaType::Red, 1)
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P1, &[MOUNTAIN, FOREST])
        .hand(P1, &[LIGHTNING_BOLT, GRIZZLY_BEARS])
        .library(P0, &[FOREST; 5])
        .library(P1, &[FOREST; 5])
        .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    assert!(s.stack.is_empty());
    let mut g = Game { s };
    g.advance_to(2, Step::PrecombatMain);
    let mountain = g.s.find_on_battlefield(P1, &MOUNTAIN).unwrap();
    let forest = g.s.find_on_battlefield(P1, &FOREST).unwrap();
    assert!(
        try_cast(
            &g.s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::tap(&[mountain])
        )
        .is_err(),
        "mana value 1 can't be cast"
    );
    try_cast(
        &g.s,
        P1,
        &GRIZZLY_BEARS,
        vec![],
        Payment::tap(&[mountain, forest]),
    )
    .expect("mana value 2 can");
    // It ends as P0's next turn begins.
    g.advance_to(3, Step::Upkeep);
    assert!(
        !g.s.continuous_effects
            .iter()
            .any(|e| matches!(e.kind, ContinuousEffectKind::PlayerAbilities { .. }))
    );
}

/// Rules 608.2h / 601.2i / 101.2: "you can cast only one more spell this
/// turn" is the number of spells you've cast this turn plus two, fixed as
/// the effect begins: with it the second spell of the turn, the third may
/// be cast and the fourth can't, however many more were cast since.
#[test]
fn only_one_more_spell_this_turn_is_counted_as_the_effect_begins() {
    let zap = |n: &str| {
        CardDefinition::instant(OracleId::new(n), n, "{0}").spell(vec![], Effect::gain_life(1))
    };
    let last_call = CardDefinition::sorcery(OracleId::new("test-last-call"), "Last Call", "{0}")
        .spell(
            vec![],
            Effect::player_gets(
                PlayerRef::Controller,
                StaticAbility::CantCast {
                    spells: ObjectFilter::spell().nth_or_later_spell_this_turn_amount(
                        Amount::Plus(
                            Box::new(Amount::spells_cast_this_turn(ObjectFilter::spell())),
                            2,
                        ),
                    ),
                    casters: Who::You,
                },
            ),
        );
    let s = Scenario::new()
        .card_in_hand(P0, zap("test-zap-1"))
        .card_in_hand(P0, last_call)
        .card_in_hand(P0, zap("test-zap-2"))
        .card_in_hand(P0, zap("test-zap-3"))
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("test-zap-1"),
        vec![],
        Payment::default(),
    ));
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("test-last-call"),
        vec![],
        Payment::default(),
    ));
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("test-zap-2"),
        vec![],
        Payment::default(),
    ));
    assert_eq!(s.player(P0).life, 22);
    assert!(
        try_cast(
            &s,
            P0,
            &OracleId::new("test-zap-3"),
            vec![],
            Payment::default()
        )
        .is_err(),
        "only one more"
    );
    // The opponent isn't restricted.
    assert!(s.command.iter().all(|&id| s.objects[&id].controller == P0));
}

/// Rules 118.9 / 601.2i: "if this spell is the first spell you've cast this
/// game, you may cast it without paying its mana cost": the spell being
/// cast isn't counted yet, every spell cast earlier in the game is (on any
/// turn), and only its caster's spells count.
#[test]
fn the_first_spell_cast_this_game_is_counted_per_player_for_the_whole_game() {
    let first = CardDefinition::instant(OracleId::new("test-first"), "First Tale", "{5}")
        .with_ability(Ability::AlternativeCost {
            cost: ManaCost::parse("{0}").unwrap(),
            condition: Some(Condition::AmountEquals {
                amount: Amount::SpellsCastThisGame(PlayerRef::Controller),
                n: 0,
            }),
            additional: vec![],
            spend_only_mana_from: None,
        })
        .spell(vec![], Effect::gain_life(1));
    let free = || Payment {
        alternative: Some(AlternativeCost::Printed),
        ..Payment::default()
    };
    let s = Scenario::new()
        .active_player(P1)
        .card_in_hand(P0, first.clone())
        .hand(P1, &[LIGHTNING_BOLT])
        .battlefield(P1, &[MOUNTAIN])
        .build();
    // The opponent's spell doesn't count for P0: P0 casts it in response.
    let mountain = s.find_on_battlefield(P1, &MOUNTAIN).unwrap();
    let s = act(
        &s,
        GameAction::cast(P1, s.find_in_hand(P1, &LIGHTNING_BOLT).unwrap())
            .targets(vec![Target::Player(P0)])
            .payment(Payment::tap(&[mountain]))
            .build(),
    );
    assert_eq!(s.player(P1).spells_cast_this_game, 1);
    let s = act(&s, GameAction::pass(P1));
    let s = cast(&s, P0, &OracleId::new("test-first"), vec![], free());
    let s = advance_until(&s, |s| s.stack.is_empty());
    assert_eq!(s.player(P0).life, 18);
    assert_eq!(s.player(P0).spells_cast_this_game, 1);

    // A spell cast on an earlier turn still counts.
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .card_in_hand(P0, first)
        .mana(P0, ManaType::Red, 1)
        .library(P0, &[FOREST; 5])
        .library(P1, &[FOREST; 5])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let mut g = Game { s };
    g.advance_to(3, Step::PrecombatMain);
    assert!(
        try_cast(&g.s, P0, &OracleId::new("test-first"), vec![], free()).is_err(),
        "not the first spell this game"
    );
}

/// Rules 601.2i / 400.7d: "when this creature enters, if it was the second
/// spell you cast this turn": the permanent is judged as the spell it was
/// (its place among its controller's spells this turn), not as a new
/// object.
#[test]
fn a_permanent_was_the_nth_spell_cast_this_turn() {
    let cleric = CardDefinition::creature(OracleId::new("test-second"), "Second", "{0}", &[], 1, 1)
        .with_ability(Ability::triggered_if(
            Trigger::this_enters(),
            Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::permanent().nth_spell_this_turn(2),
            },
            vec![],
            Effect::gain_life(5),
        ));
    let zap = CardDefinition::instant(OracleId::new("test-zap"), "Zap", "{0}")
        .spell(vec![], Effect::gain_life(1));
    let run = |first: bool| {
        let mut b = Scenario::new().card_in_hand(P0, cleric.clone());
        if first {
            b = b.card_in_hand(P0, zap.clone());
        }
        let s = b.build();
        let s = if first {
            resolve_top(&cast(
                &s,
                P0,
                &OracleId::new("test-zap"),
                vec![],
                Payment::default(),
            ))
        } else {
            s
        };
        let s = cast(
            &s,
            P0,
            &OracleId::new("test-second"),
            vec![],
            Payment::default(),
        );
        advance_until(&s, |s| s.stack.is_empty()).player(P0).life
    };
    assert_eq!(run(true), 26, "the second spell: 1 + 5");
    assert_eq!(run(false), 20, "the first spell");
}

/// Rules 307.1 / 101.2: "each opponent can cast spells only any time they
/// could cast a sorcery": an instant on the other player's turn can't be
/// cast; in their own main phase with an empty stack it can.
#[test]
fn opponents_cast_spells_only_as_sorceries() {
    let raveler = CardDefinition::enchantment(OracleId::new("test-raveler"), "Test Raveler", "{0}")
        .with_ability(Ability::Static(StaticAbility::ForPlayers {
            players: ControllerFilter::Opponent,
            ability: Box::new(StaticAbility::CastOnlyAsSorcery),
        }));
    let base = |active: PlayerId| {
        Scenario::new()
            .active_player(active)
            .permanent(P0, raveler.clone())
            .hand(P1, &[LIGHTNING_BOLT])
            .mana(P1, ManaType::Red, 1)
            .build()
    };
    let s = base(P0);
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    let bolt = s.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
    let at_p0 = |s: &GameState| {
        apply(
            s,
            GameAction::cast(P1, bolt)
                .targets(vec![Target::Player(P0)])
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(at_p0(&s).is_err(), "not on P0's turn");
    let s = base(P1);
    let bolt2 = s.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
    assert!(
        apply(
            &s,
            GameAction::cast(P1, bolt2)
                .targets(vec![Target::Player(P0)])
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE
        )
        .is_ok(),
        "in their own main phase"
    );
}

/// Rule 601.2i: "if you cast it during your main phase" in a permanent's
/// own triggered ability (addendum on an Aura's "when this enters") is
/// judged as the spell became cast and kept by the permanent it became; a
/// permanent put onto the battlefield without being cast never was.
#[test]
fn rule_601_2i_a_permanents_trigger_judges_how_it_was_cast() {
    let card = || {
        CardDefinition::creature(
            OracleId::new("test-cast-in-main"),
            "Cast In Main",
            "{0}",
            &["Bear"],
            1,
            1,
        )
        .with_ability(Ability::triggered_if(
            Trigger::this_enters(),
            Condition::WhenCast(Box::new(Condition::YourTurn)),
            vec![],
            Effect::gain_life(3),
        ))
    };
    let s = Scenario::new().card_in_hand(P0, card()).build();
    let id = s.find_in_hand_named(P0, "Cast In Main").unwrap();
    let s = resolve_top(&cast_from(&s, P0, id, vec![], Payment::default()).unwrap());
    assert_eq!(s.stack.len(), 1, "the trigger");
    assert_eq!(resolve_top(&s).player(P0).life, 23);

    let s = Scenario::new().permanent(P0, card()).build();
    assert!(s.stack.is_empty());
}

/// "You control an artifact".
fn you_control_an_artifact() -> Condition {
    Condition::AmountAtLeast {
        amount: Amount::Aggregate {
            over: Objects::Matching(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .you_control(),
            ),
            what: Aggregate::Count,
        },
        n: 1,
    }
}

/// Rules 113.6e / 601.3d: "this spell has flash as long as you control an
/// artifact" may be cast at instant speed while you do, and the spell then
/// has flash on the stack, so "whenever you cast a spell that has flash"
/// triggers (Slitherwisp and Mutual Destruction); "you may cast this spell
/// as though it had flash if you control an artifact" (601.3b-d) gives the
/// spell no flash, so it doesn't.
#[test]
fn a_spell_that_has_flash_as_long_as_has_it_on_the_stack() {
    let watcher =
        CardDefinition::enchantment(OracleId::new("test-flash-watcher"), "Flash Watcher", "{0}")
            .with_ability(
                Ability::triggered(
                    Trigger::you_cast(ObjectFilter::spell().with_keyword(Keyword::Flash)),
                    vec![],
                    Effect::gain_life(1),
                )
                .with_text("Whenever you cast a spell that has flash, you gain 1 life."),
            );
    for (has_flash, triggers) in [(true, true), (false, false)] {
        let flash = if has_flash {
            Ability::has_flash_as_long_as(you_control_an_artifact())
        } else {
            Ability::FlashIf(you_control_an_artifact())
        };
        let ambush = CardDefinition::sorcery(OracleId::new("test-ambush"), "Test Ambush", "{0}")
            .with_ability(flash)
            .spell(vec![], Effect::draw(0));
        let s = Scenario::new()
            .step(Step::Upkeep)
            .permanent(P0, watcher.clone())
            .battlefield(P0, &[SOL_RING])
            .card_in_hand(P0, ambush)
            .build();
        let card = s.find_in_hand_named(P0, "Test Ambush").unwrap();
        assert!(
            !s.has_keyword(card, Keyword::Flash),
            "113.6e: not in hand ({has_flash})"
        );
        let s = cast_from(&s, P0, card, vec![], Payment::from_pool())
            .expect("601.3d: cast as though it had flash");
        assert_eq!(
            s.stack.len(),
            1 + triggers as usize,
            "the trigger ({has_flash})"
        );
        let spell = s
            .stack
            .iter()
            .find_map(|e| match e.source {
                mtg_engine::stack::StackSource::Spell(id) => Some(id),
                _ => None,
            })
            .expect("the spell");
        assert_eq!(s.has_keyword(spell, Keyword::Flash), has_flash);
    }
}

/// Rule 601.2i: "target spell that's the second spell cast this turn"
/// counts every player's spells: the opponent's first spell, cast after
/// the active player's, is the second spell cast this turn, and the active
/// player's first isn't.
#[test]
fn rule_601_2i_the_nth_spell_cast_this_turn_counts_every_players_spells() {
    let zap = |id: &str| {
        CardDefinition::instant(OracleId::new(id), "Zap", "{0}").spell(vec![], Effect::gain_life(1))
    };
    let guess = CardDefinition::instant(OracleId::new("test-guess"), "Guess", "{0}").spell(
        vec![TargetSpec::object(
            ObjectFilter::spell().nth_spell_cast_this_turn(2),
        )],
        Effect::counter(0),
    );
    let s = Scenario::new()
        .card_in_hand(P0, zap("test-zap-0"))
        .card_in_hand(P0, guess)
        .card_in_hand(P1, zap("test-zap-1"))
        .build();
    let s = cast(
        &s,
        P0,
        &OracleId::new("test-zap-0"),
        vec![],
        Payment::default(),
    );
    let first = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &OracleId::new("test-zap-1"),
        vec![],
        Payment::default(),
    );
    let second = spell_at(&s, 1);
    let s = act(&s, GameAction::pass(P1));
    let guess = s.find_in_hand(P0, &OracleId::new("test-guess")).unwrap();
    let at = |t: ObjectId| {
        apply(
            &s,
            GameAction::cast(P0, guess)
                .targets(vec![Target::Object(t)])
                .payment(Payment::default())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(at(first).is_err(), "the first spell cast this turn");
    assert!(at(second).is_ok(), "the second spell cast this turn");
}

/// Rules 601.2a / 400.7d: "if you cast it" asks who cast the spell the
/// permanent was, whoever controls the permanent now: your creature given
/// to the opponent was still cast by you, and a permanent put onto the
/// battlefield without being cast was cast by no one.
#[test]
fn rule_601_2a_who_cast_a_permanent_is_remembered_through_a_control_change() {
    let probe = CardDefinition::artifact(OracleId::new("test-who-cast"), "Who Cast", "{0}")
        .with_ability(Ability::activated(
            vec![],
            vec![TargetSpec::creature()],
            Effect::when(
                Condition::Matches {
                    what: Objects::Target(0),
                    filter: ObjectFilter::creature().cast_by(ControllerFilter::You),
                },
                Effect::gain_life(1),
            ),
        ));
    let s = Scenario::new()
        .permanent(P0, probe)
        .hand(P0, &[GRIZZLY_BEARS, HARMLESS_OFFERING])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = give_away(&s, P0, bears);
    let probe = s
        .find_on_battlefield(P0, &OracleId::new("test-who-cast"))
        .unwrap();
    let probe_on = |t: ObjectId| {
        resolve_top(&act(
            &s,
            GameAction::activate(P0, probe, 0)
                .targets(vec![Target::Object(t)])
                .build(),
        ))
        .player(P0)
        .life
    };
    assert_eq!(
        probe_on(bears),
        21,
        "cast by you, controlled by the opponent"
    );
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert_eq!(probe_on(cub), 20, "never cast");
}

/// Rules 601.2i / 601.3a / 105.1: "players can't cast spells that share a
/// color with the spell most recently cast this turn": only the latest, by
/// the colors it was cast with.
#[test]
fn spells_sharing_a_color_with_the_latest_spell_cast_cant_be_cast() {
    let maze = CardDefinition::enchantment(OracleId::new("Maze"), "Maze", "{0}").with_ability(
        Ability::Static(StaticAbility::CantCast {
            spells: ObjectFilter::spell().shares_with_events(
                SharedQuality::Color,
                EventFilter::cast(Who::Any, ObjectFilter::spell()).latest(),
                Window::ThisTurn,
            ),
            casters: Who::Any,
        }),
    );
    let instant = |name: &str, colors: &[Color]| {
        CardDefinition::instant(OracleId::new(name), name, "{0}")
            .with_color_indicator(colors)
            .spell(vec![], Effect::gain_life(1))
    };
    let s = Scenario::new()
        .permanent(P1, maze)
        .card_in_hand(P0, instant("Red", &[Color::Red]))
        .card_in_hand(P0, instant("Red-Blue", &[Color::Red, Color::Blue]))
        .card_in_hand(P0, instant("Green", &[Color::Green]))
        .card_in_hand(P0, instant("Grey", &[]))
        .build();
    let card = |s: &GameState, name: &str| {
        s.player(P0)
            .hand
            .iter()
            .copied()
            .find(|c| s.object(*c).unwrap().card.name == name)
            .unwrap()
    };
    let cast =
        |s: &GameState, name: &str| cast_from(s, P0, card(s, name), vec![], Payment::default());
    // The first spell each turn isn't affected.
    let s = cast(&s, "Red").unwrap();
    assert!(cast(&s, "Red-Blue").is_err());
    let green = cast(&s, "Green").unwrap();
    assert!(cast(&green, "Red-Blue").is_ok(), "green is the latest");
    let grey = cast(&s, "Grey").unwrap();
    assert!(cast(&grey, "Red-Blue").is_ok(), "colorless shares none");
    // Still the latest after it has left the stack.
    assert!(cast(&resolve_stack(&s), "Red-Blue").is_err());
}

/// Rule 603.7g: "you may cast this spell as though it had flash. If you
/// cast it any time a sorcery couldn't have been cast, its controller
/// sacrifices it at the beginning of the next cleanup step" is about
/// casting it by that ability: not if another effect let it be cast then
/// (Necromancy's and Parapet's rulings).
#[test]
fn rule_603_7g_no_sacrifice_when_another_effect_gave_it_flash() {
    let hasty = CardDefinition::enchantment(OracleId::new("hasty"), "Hasty", "{0}")
        .with_ability(Ability::Static(StaticAbility::CastAsThoughFlash {
            spells: ObjectFilter::attached_self(),
        }))
        .with_ability(Ability::Static(
            StaticAbility::DelayedIfCastWithoutSorceryTiming {
                at: state::DelayedAt::NextCleanup,
                effect: Box::new(Effect::its_controller_sacrifices(Objects::Target(0))),
            },
        ));
    let orrery = CardDefinition::artifact(OracleId::new("orrery"), "Orrery", "{4}").with_ability(
        Ability::Static(StaticAbility::CastAsThoughFlash {
            spells: ObjectFilter::spell(),
        }),
    );
    for with_orrery in [false, true] {
        let mut scenario = Scenario::new()
            .step(Step::Upkeep)
            .card_in_hand(P0, hasty.clone())
            .unknown_library(P0, 9)
            .unknown_library(P1, 9);
        if with_orrery {
            scenario = scenario.permanent(P0, orrery.clone());
        }
        let s = scenario.build();
        let card = s.player(P0).hand[0];
        let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
        assert!(s.find_on_battlefield_named(P0, "Hasty").is_some());
        let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
        assert_eq!(
            s.find_on_battlefield_named(P0, "Hasty").is_some(),
            with_orrery
        );
    }
}

/// Rules 601.3 / 603.7g: when both its own ability and another effect let
/// it be cast now, the player says which one they use
/// (`AdditionalCost::OwnFlash`): by its own, it's sacrificed. Offered
/// (`CastInfo::own_flash`) only when there's that choice.
#[test]
fn rule_601_3_the_player_chooses_which_effect_gives_a_spell_flash() {
    let own = || {
        Ability::Static(StaticAbility::CastAsThoughFlash {
            spells: ObjectFilter::attached_self(),
        })
    };
    let hasty = CardDefinition::enchantment(OracleId::new("hasty"), "Hasty", "{0}")
        .with_ability(own())
        .with_ability(Ability::Static(
            StaticAbility::DelayedIfCastWithoutSorceryTiming {
                at: state::DelayedAt::NextCleanup,
                effect: Box::new(Effect::its_controller_sacrifices(Objects::Target(0))),
            },
        ));
    // Nothing depends on how this one is cast.
    let plain =
        CardDefinition::enchantment(OracleId::new("plain"), "Plain", "{0}").with_ability(own());
    let orrery = CardDefinition::artifact(OracleId::new("orrery"), "Orrery", "{4}").with_ability(
        Ability::Static(StaticAbility::CastAsThoughFlash {
            spells: ObjectFilter::spell(),
        }),
    );
    let build = |step, with_orrery: bool| {
        let mut scenario = Scenario::new()
            .step(step)
            .card_in_hand(P0, hasty.clone())
            .card_in_hand(P0, plain.clone())
            .hand(P0, &[GRIZZLY_BEARS])
            .unknown_library(P0, 9)
            .unknown_library(P1, 9);
        if with_orrery {
            scenario = scenario.permanent(P0, orrery.clone());
        }
        scenario.build()
    };
    let offered = |s: &GameState, i: usize| {
        let info = queries::cast_info(s, s.player(P0).hand[i], false).unwrap();
        assert_eq!(info.own_flash, info.labels.own_flash.is_some());
        info.own_flash
    };
    assert!(!offered(&build(Step::Upkeep, false), 0), "only its own");
    assert!(
        !offered(&build(Step::PrecombatMain, true), 0),
        "a sorcery could be cast"
    );
    let s = build(Step::Upkeep, true);
    assert!(offered(&s, 0));
    assert!(!offered(&s, 1));
    assert!(!offered(&s, 2));
    let named = || Payment {
        additional: vec![AdditionalCost::OwnFlash],
        ..Payment::default()
    };
    let bears = s.player(P0).hand[2];
    let refused = cast_from(&s, P0, bears, vec![], named()).unwrap_err();
    assert!(
        refused.to_string().contains("ability of its own"),
        "{refused}"
    );
    let survives = |s: &GameState| {
        let cast = cast_from(s, P0, s.player(P0).hand[0], vec![], named()).unwrap();
        let s = advance_until(&resolve_top(&cast), |s| {
            s.turn.number == 2 && s.turn.step == Step::Upkeep
        });
        s.find_on_battlefield_named(P0, "Hasty").is_some()
    };
    assert!(!survives(&s));
    // A sorcery could have been cast then, whatever is named.
    assert!(survives(&build(Step::PrecombatMain, true)));
}

/// Rules 118.9 / 611.2f: "rather than pay the mana cost of the next spell
/// you cast this turn, you may pay life equal to that spell's mana value":
/// offered for the next spell, whose X is then 0 (107.3b), and used up by
/// it whether or not the life is paid.
#[test]
fn an_alternative_cost_for_the_next_spell() {
    let offer = CardDefinition::instant(OracleId::new("test-offer"), "Offer", "{0}").spell(
        vec![],
        Effect::NextSpellThisTurn {
            spells: ObjectFilter::spell(),
            ability: Box::new(Ability::Static(StaticAbility::SpellAlternativeCost {
                spells: ObjectFilter::in_zone(FilterZone::Any),
                cost: ManaCost::default(),
                once_each_turn: false,
                casters: Who::You,
                x_is: None,
                other: vec![Cost::PayLifeAmount(Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::ManaValue,
                })],
                as_though_flash: false,
            })),
        },
    );
    let gain = |name: &str, cost: &str| {
        CardDefinition::instant(OracleId::new(name), name, cost).spell(
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::X,
            },
        )
    };
    let s = Scenario::new()
        .card_in_hand(P0, offer)
        .card_in_hand(P0, gain("Three", "{1}{G}{G}"))
        .card_in_hand(P0, gain("Large", "{X}{G}"))
        .mana(P0, ManaType::Green, 3)
        .build();
    let named = |s: &GameState, name: &str| s.find_in_hand_named(P0, name).unwrap();
    let by_life = || Payment {
        alternative: Some(AlternativeCost::Allowed),
        ..Payment::default()
    };
    assert!(cast_from(&s, P0, named(&s, "Three"), vec![], by_life()).is_err());
    let s =
        resolve_top(&cast_from(&s, P0, named(&s, "Offer"), vec![], Payment::default()).unwrap());
    let info = queries::cast_info(&s, named(&s, "Three"), false).unwrap();
    let words: Vec<_> = info.keyword_costs.iter().map(|o| o.cost.clone()).collect();
    assert_eq!(words, ["Pay 3 life"]);

    let paid = cast_from(&s, P0, named(&s, "Three"), vec![], by_life()).unwrap();
    assert_eq!(paid.player(P0).life, 17);
    assert!(paid.next_spell_effects.is_empty());
    assert!(cast_from(&paid, P0, named(&paid, "Large"), vec![], by_life()).is_err());

    // With {X} in its mana cost: 0.
    let large = |x: u32| {
        apply(
            &s,
            GameAction::cast(P0, named(&s, "Large"))
                .x(x)
                .payment(by_life())
                .build(),
            &ApplyFlags::default(),
        )
    };
    assert!(large(2).is_err());
    assert_eq!(large(0).unwrap().player(P0).life, 19);

    // Declined: that was the next spell.
    let three = named(&s, "Three");
    let declined = cast_from(&s, P0, three, vec![], Payment::from_pool()).unwrap();
    assert_eq!(declined.player(P0).life, 20);
    assert!(declined.next_spell_effects.is_empty());
}

/// Rule 601.3d: "you may cast this spell as though it had flash if it
/// targets a permanent you control" is judged with the targets proposed, and
/// what a client is offered then is only such a target. Another way to cast
/// it now frees it (Leyline of Anticipation), and so does sorcery timing.
#[test]
fn flash_if_it_targets_a_permanent_you_control() {
    let photo = || {
        CardDefinition::sorcery(OracleId::new("test-photo"), "Test Photo", "{0}")
            .with_ability(Ability::FlashIf(Condition::Matches {
                what: Objects::Target(0),
                filter: ObjectFilter::permanent().you_control(),
            }))
            .with_ability(Ability::flashback("{1}"))
            .spell(vec![TargetSpec::creature()], Effect::gain_life(2))
    };
    let flash_for_all =
        CardDefinition::artifact(OracleId::new("test-leyline"), "Test Leyline", "{0}")
            .with_ability(Ability::Static(StaticAbility::CastAsThoughFlash {
                spells: ObjectFilter::spell(),
            }));
    let position = |mine: bool| {
        let s = Scenario::new()
            .battlefield(P1, &[BEAR_CUB])
            .card_in_hand(P0, photo())
            .card_in_graveyard(P0, photo())
            .mana(P0, ManaType::Colorless, 1);
        if mine {
            s.battlefield(P0, &[SHIVAN_DRAGON])
        } else {
            s
        }
    };
    let s = position(true).step(Step::Upkeep).build();
    let dragon = s.find_on_battlefield(P0, &SHIVAN_DRAGON).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let from_hand = s.find_in_hand_named(P0, "Test Photo").unwrap();
    let from_graveyard = s.player(P0).graveyard[0];
    let flashback = Payment {
        alternative: Some(AlternativeCost::Flashback),
        ..Payment::from_pool()
    };
    for (card, payment) in [
        (from_hand, Payment::from_pool()),
        (from_graveyard, flashback),
    ] {
        let cast = |t| cast_from(&s, P0, card, vec![Target::Object(t)], payment.clone());
        assert_eq!(cast(bear).unwrap_err(), InvalidAction::SorceryTiming);
        assert_eq!(resolve_top(&cast(dragon).unwrap()).player(P0).life, 22);
        let Some(GameAction::CastSpell { targets, .. }) =
            queries::cast_action(&s, card, false, None)
        else {
            panic!("it can be cast targeting the Dragon");
        };
        assert_eq!(targets, vec![Target::Object(dragon)]);
        let options = queries::target_options(&s, P0, &queries::TargetQuery::spell(card)).unwrap();
        assert_eq!(options[0].legal, vec![Target::Object(dragon)]);
    }

    let s = position(false).step(Step::Upkeep).build();
    let card = s.find_in_hand_named(P0, "Test Photo").unwrap();
    assert!(!queries::can_cast(&s, card, false, None));

    let anytime = position(true)
        .step(Step::Upkeep)
        .permanent(P0, flash_for_all)
        .build();
    for s in [position(true).build(), anytime] {
        let card = s.find_in_hand_named(P0, "Test Photo").unwrap();
        let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
        let options = queries::target_options(&s, P0, &queries::TargetQuery::spell(card)).unwrap();
        assert_eq!(options[0].legal.len(), 2);
        assert!(
            cast_from(
                &s,
                P0,
                card,
                vec![Target::Object(bear)],
                Payment::from_pool()
            )
            .is_ok()
        );
    }
}

/// "[Creature] spells you control are artifacts in addition to their other
/// types": nothing about creature cards anywhere else.
fn creature_spells_are_artifacts() -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("test-forge"), "Test Forge", "{0}").with_ability(
        Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::spell()
                .you_control()
                .with_type(CardType::Creature),
            changes: CharacteristicChanges {
                add_types: vec![CardType::Artifact],
                ..Default::default()
            },
        }),
    )
}

fn artifact_spell() -> ObjectFilter {
    ObjectFilter::spell().with_type(CardType::Artifact)
}

/// Rules 601.3 / 601.3e: a permission for artifact spells looks at the spell
/// the card would be, with the continuous effects that then apply to it.
#[test]
fn a_permission_for_some_spells_sees_the_spell_with_the_effects_on_it() {
    let offer = CardDefinition::instant(OracleId::new("test-offer"), "Offer", "{0}").spell(
        vec![],
        Effect::CastIfAble {
            what: Objects::Matching(ObjectFilter::card_in_graveyard().you_own()),
            player: PlayerRef::Controller,
            free: true,
            optional: true,
            exiled_instead_of_graveyard: false,
            cost: None,
            any_mana: false,
            less: 0,
            transformed: false,
            face_down: false,
            spell_max_mana_value: None,
            spells: Some(artifact_spell()),
        },
    );
    let offered = |forge: bool| {
        let s = Scenario::new()
            .graveyard(P0, &[GRIZZLY_BEARS])
            .card_in_hand(P0, offer.clone());
        let s = match forge {
            true => s.permanent(P0, creature_spells_are_artifacts()),
            false => s,
        }
        .build();
        let card = s.find_in_hand_named(P0, "Offer").unwrap();
        resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap())
    };
    assert!(offered(false).pending.is_none(), "not an artifact spell");
    let s = offered(true);
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        !s.characteristics(bears)
            .unwrap()
            .has_type(CardType::Artifact)
    );
    assert!(queries::cast_action(&s, bears, false, None).is_some());
    let s = resolve_top(&cast_from(&s, P0, bears, vec![], free()).unwrap());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Rules 601.2a / 601.2f / 601.3: so do cost changes, "as though it had
/// flash", "can't cast" and "the next [artifact] spell you cast".
#[test]
fn effects_on_some_spells_see_the_spell_with_the_effects_on_it() {
    let rule = |name: &str, st: StaticAbility| {
        CardDefinition::enchantment(OracleId::new(name), name, "{0}")
            .with_ability(Ability::Static(st))
    };
    let cheaper = rule(
        "Cheaper",
        StaticAbility::CostReduction {
            spells: artifact_spell(),
            amount: 1,
            per: None,
        },
    );
    let flash = rule(
        "Flash",
        StaticAbility::CastAsThoughFlash {
            spells: artifact_spell(),
        },
    );
    let banned = rule(
        "Banned",
        StaticAbility::CantCast {
            spells: artifact_spell(),
            casters: Who::Any,
        },
    );
    let start = |forge: bool, rule: &CardDefinition, mana, step| {
        let s = Scenario::new()
            .step(step)
            .hand(P0, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Green, mana)
            .permanent(P0, rule.clone());
        match forge {
            true => s.permanent(P0, creature_spells_are_artifacts()),
            false => s,
        }
        .build()
    };
    let main = Step::PrecombatMain;
    for (rule, mana, step, plain, forged) in [
        (&cheaper, 1, main, false, true),
        (&flash, 2, Step::BeginningOfCombat, false, true),
        (&banned, 2, main, true, false),
    ] {
        for (forge, castable) in [(false, plain), (true, forged)] {
            let s = start(forge, rule, mana, step);
            let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
            let cast = try_cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
            assert_eq!(cast.is_ok(), castable, "{} {forge}", rule.name);
            let offered = queries::cast_action(&s, bears, false, None).is_some();
            assert_eq!(offered, castable, "{} {forge}", rule.name);
        }
    }
    // Rule 611.2f: "the next artifact spell you cast this turn has haste".
    let next = CardDefinition::instant(OracleId::new("test-next"), "Next", "{0}").spell(
        vec![],
        Effect::NextSpellThisTurn {
            spells: artifact_spell(),
            ability: Box::new(Ability::Keyword(Keyword::Haste)),
        },
    );
    for forge in [false, true] {
        let s = Scenario::new()
            .hand(P0, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Green, 2)
            .card_in_hand(P0, next.clone());
        let s = match forge {
            true => s.permanent(P0, creature_spells_are_artifacts()),
            false => s,
        }
        .build();
        let card = s.find_in_hand_named(P0, "Next").unwrap();
        let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
        let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
        assert_eq!(s.next_spell_effects.is_empty(), forge, "used up");
    }
}

/// Rules 601.2b / 601.2f: X is announced before the total cost is
/// determined, so "costs {2} less for each counter removed this way" counts
/// the X counters the spell's additional cost removes.
#[test]
fn a_reduction_naming_x_reads_the_x_announced() {
    let counters =
        |id, n| AdditionalCost::RemoveCountersOfKind(vec![(id, CounterKind::PlusOnePlusOne, n)]);
    let titan = CardDefinition::creature(
        OracleId::new("test-titan"),
        "Titan",
        "{6}{G}",
        &["Beast"],
        6,
        6,
    )
    .with_ability(Ability::AdditionalCost(Cost::RemoveCountersFrom {
        from: ObjectFilter::creature().you_control(),
        counter: Some(CounterKind::PlusOnePlusOne),
        count: Amount::X,
        one_object: false,
    }))
    .with_ability(Ability::CostsLessBy(Amount::Scaled(Box::new(Amount::X), 2)));
    let s = Scenario::new()
        .card_in_hand(P0, titan)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 4)
        .mana(P0, ManaType::Green, 3)
        .build();
    let card = s.find_in_hand_named(P0, "Titan").unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let paying = |x: u32| {
        let action = GameAction::cast(P0, card)
            .x(x)
            .payment(Payment {
                additional: vec![counters(bears, x)],
                ..Payment::from_pool()
            })
            .build();
        apply(&s, action, &ApplyFlags::NONE)
    };
    assert!(paying(1).is_err(), "five mana");
    assert_eq!(paying(2).unwrap().player(P0).mana_pool.total(), 0);
    // {G} is never reduced (118.7a).
    assert_eq!(paying(4).unwrap().player(P0).mana_pool.total(), 2);
    // The client's own way to cast it pays what applying it asks.
    let action = queries::cast_action(&s, card, false, None).expect("castable with X = 2");
    act(&s, action);
}

/// Rules 607.2d / 608.2h: "the next spell of the chosen type you cast this
/// turn ...": the type is the one its source had chosen as the ability
/// resolved, even when the source is gone by the time the spell is cast.
#[test]
fn the_next_spell_of_the_chosen_type_after_its_source_left() {
    let of_type = || {
        ObjectFilter::spell()
            .with_type(CardType::Creature)
            .chosen_type()
    };
    let icon = CardDefinition::artifact(OracleId::new("test-icon"), "Test Icon", "{0}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::CreatureType))
        .with_ability(Ability::activated(
            vec![Cost::SacrificeThis],
            vec![],
            Effect::NextSpellThisTurn {
                spells: of_type(),
                ability: Box::new(Ability::Static(StaticAbility::CastAsThoughFlash {
                    spells: of_type(),
                })),
            },
        ));
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::Upkeep)
        .turn(2)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .card_in_hand(P0, icon)
        .hand(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .battlefield(P0, &[FOREST, FOREST, PLAINS])
        .active_player(P0)
        .step(Step::PrecombatMain)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("test-icon"),
        vec![],
        Payment::default(),
    ));
    let s = name(&s, P0, "Bear");
    let icon = s.find_on_battlefield_named(P0, "Test Icon").unwrap();
    // At the end step, where only an instant or a spell with flash is cast.
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    let s = resolve_top(&activate(&s, P0, icon, 1, vec![], Payment::default()).unwrap());
    assert!(s.object(icon).is_none(), "sacrificed");
    let sources = |land: &OracleId| -> Vec<ObjectId> {
        s.permanents()
            .filter(|o| o.card.oracle_id.as_ref() == Some(land))
            .map(|o| o.id)
            .collect()
    };
    let lions = s.find_in_hand(P0, &SAVANNAH_LIONS).unwrap();
    assert!(cast_from(&s, P0, lions, vec![], Payment::tap(&sources(&PLAINS))).is_err());
    let cub = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    cast_from(&s, P0, cub, vec![], Payment::tap(&sources(&FOREST))).expect("the chosen type");
}

/// Rules 601.2a / 601.2g-h: a card is on the stack before any of its costs
/// are paid, so nothing a cost does finds it where it was cast from: not
/// what returns the card as a permanent leaves ("until this creature leaves
/// the battlefield"), nor a mill of the library it was on top of.
#[test]
fn a_cost_doesnt_move_the_card_being_cast_from_where_it_was() {
    let altar = || {
        CardDefinition::artifact(OracleId::new("test-altar"), "Altar", "{0}").with_ability(
            Ability::mana_ability(
                vec![Cost::SacrificeMatching(
                    ObjectFilter::creature().you_control(),
                )],
                Effect::produce(ManaProduce::Fixed(vec![ManaType::Colorless])),
            ),
        )
    };
    let paid_by = |source: ObjectId, costs: Vec<AdditionalCost>| Payment {
        mana_sources: vec![ManaSource::new(source, 0, None).paying(costs)],
        ..Payment::default()
    };
    let body = |id: &'static str, name: &'static str| {
        CardDefinition::creature(OracleId::new(id), name, "{1}", &["Human"], 2, 2)
    };

    // Exiled until its captor leaves, and castable while exiled.
    let captor = body("test-captor", "Captor").with_ability(Ability::triggered(
        Trigger::this_enters(),
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::Exile {
                what: Objects::Target(0),
                until_source_leaves: true,
            }
            .named("exiled"),
            Effect::MayPlay {
                what: Objects::named("exiled"),
                choose: None,
                until: PlayUntil::WhileExiled,
                free: false,
                cast_only: true,
                terms: PlayTerms::default(),
            },
        ]),
    ));
    let s = Scenario::new()
        .permanent(P0, altar())
        .permanent(P1, body("test-captive", "Captive"))
        .card_in_hand(P0, captor)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let captive = s.find_on_battlefield_named(P1, "Captive").unwrap();
    let card = s.find_in_hand_named(P0, "Captor").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(captive)]));
    let captor = s.find_on_battlefield_named(P0, "Captor").unwrap();
    let altar_there = s.find_on_battlefield_named(P0, "Altar").unwrap();
    let exiled = s.exile[0];
    let payment = paid_by(altar_there, vec![AdditionalCost::Sacrifice(captor)]);
    let s = cast_from(&s, P0, exiled, vec![], payment).unwrap();
    assert!(s.object(captor).is_none(), "sacrificed");
    assert!(s.exile.is_empty());
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield_named(P0, "Captive").is_some());
    assert!(s.find_on_battlefield_named(P1, "Captive").is_none());

    // Cast from the top of the library: the card under it is milled.
    let sight = CardDefinition::enchantment(OracleId::new("test-sight"), "Sight", "{0}")
        .with_ability(Ability::Static(StaticAbility::MayPlay {
            exiled_instead_of_graveyard: false,
            filter: ObjectFilter::card_in_library()
                .you_control()
                .top_of_library(),
            cast_only: false,
            free: false,
            once_per_type: false,
            condition: None,
            additional_costs: vec![],
            life_for_mana_value: false,
        }));
    let mill = CardDefinition::artifact(OracleId::new("test-mill"), "Mill", "{0}").with_ability(
        Ability::mana_ability(
            vec![Cost::Mill(1)],
            Effect::produce(ManaProduce::Fixed(vec![ManaType::Colorless])),
        ),
    );
    let s = Scenario::new()
        .permanent(P0, sight)
        .permanent(P0, mill)
        .card_in_library(P0, body("test-first", "First"))
        .card_in_library(P0, body("test-second", "Second"))
        .library(P0, &[FOREST])
        .build();
    let mill = s.find_on_battlefield_named(P0, "Mill").unwrap();
    let top = s.player(P0).library[0];
    let (first, second) = (
        s.object(top).unwrap().card.name.clone(),
        s.object(s.player(P0).library[1]).unwrap().card.name.clone(),
    );
    let s = cast_from(&s, P0, top, vec![], paid_by(mill, vec![])).unwrap();
    let milled = s.player(P0).graveyard[0];
    assert_eq!(s.object(milled).unwrap().card.name, second);
    assert_eq!(s.player(P0).library.len(), 1);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield_named(P0, &first).is_some());
}
