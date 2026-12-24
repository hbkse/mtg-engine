//! A spell's own static abilities: those of an instant or sorcery function
//! on the stack (rule 113.6: "if this spell was kicked, it has split
//! second"), and a restriction on the mana that may pay for it however it's
//! cast (rules 106.6, 601.2h: "spend only mana produced by basic lands to
//! cast this spell").

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

/// "Kicker {R}. If this spell was kicked, it has split second. Deal 1
/// damage to any target." for {R}.
fn quake() -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-quake"), "Quake", "{R}")
        .with_ability(Ability::kicker("{R}"))
        .with_ability(Ability::as_long_as(
            Condition::Kicked,
            StaticAbility::GrantAbility {
                filter: ObjectFilter::in_zone(FilterZone::Stack).this(),
                ability: Box::new(Ability::Keyword(Keyword::SplitSecond)),
            },
        ))
        .spell(vec![TargetSpec::any_target()], Effect::damage(1, 0))
}

fn shock() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-shock"), "Shock", "{0}")
        .spell(vec![TargetSpec::any_target()], Effect::damage(2, 0))
}

/// Rules 113.6 / 702.61a / 702.33d: kicked, the sorcery has split second
/// while on the stack: no spell can be cast in response; unkicked, one can.
#[test]
fn rule_113_6_a_spells_static_ability_functions_on_the_stack() {
    for kicked in [false, true] {
        let s = Scenario::new()
            .card_in_hand(P0, quake())
            .card_in_hand(P0, shock())
            .mana(P0, ManaType::Red, 2)
            .build();
        let quake = s.find_in_hand_named(P0, "Quake").unwrap();
        let mut p = Payment::from_pool();
        if kicked {
            p.additional = vec![AdditionalCost::Kicker { times: 1 }];
        }
        let s = cast_from(&s, P0, quake, vec![Target::Player(P1)], p).unwrap();
        let shock = s.find_in_hand_named(P0, "Shock").unwrap();
        let response = cast_from(&s, P0, shock, vec![Target::Player(P1)], Payment::default());
        assert_eq!(response.is_err(), kicked, "kicked: {kicked}");
        // Once it has resolved, split second is gone.
        let s = resolve_top(&s);
        assert!(cast_from(&s, P0, shock, vec![Target::Player(P1)], Payment::default()).is_ok());
    }
}

/// "Spend only mana produced by basic lands to cast this spell." 3/3 for
/// {2}{G}.
fn dinosaur() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-dino"),
        "Dino",
        "{2}{G}",
        &["Dinosaur"],
        3,
        3,
    )
    .with_ability(Ability::spend_only_mana_from(
        ObjectFilter::permanent()
            .with_type(CardType::Land)
            .supertype(Supertype::Basic),
    ))
}

/// Rules 106.6 / 601.2h: only basic lands' mana pays for it; a nonbasic
/// land's mana can't, and auto-payment taps only basics.
#[test]
fn rule_601_2h_spend_only_mana_produced_by_basic_lands() {
    let s = Scenario::new()
        .card_in_hand(P0, dinosaur())
        .battlefield(P0, &[FOREST, FOREST, FOREST, LLANOWAR_ELVES])
        .build();
    let dino = s.find_in_hand_named(P0, "Dino").unwrap();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    assert!(cast_from(&s, P0, dino, vec![], Payment::tap(&forests)).is_ok());
    assert!(
        cast_from(
            &s,
            P0,
            dino,
            vec![],
            Payment::tap(&[forests[0], forests[1], elves])
        )
        .is_err(),
        "the Elves' mana can't pay for it"
    );
    let info = mtg_engine::queries::cast_info(&s, dino, false).unwrap();
    assert!(info.labels.mana_from.is_some());
    let auto = mtg_engine::queries::auto_payment(&s, &GameAction::cast(P0, dino).build()).unwrap();
    let s = apply(&s, auto, &ApplyFlags::NONE).unwrap();
    assert!(
        !s.object(elves).unwrap().tapped,
        "auto-payment tapped the Forests"
    );
}

/// Counters target spell for {U}.
fn counterspell() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-counter"), "Counter", "{U}").spell(
        vec![TargetSpec::object(ObjectFilter::spell())],
        Effect::counter(0),
    )
}

/// "As long as this spell is on the stack, spells that target it cost {2}
/// more to cast. This spell deals 1 damage to any target."
fn torch() -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-torch"), "Torch", "{0}")
        .with_ability(Ability::as_long_as(
            Condition::this_spell_on_the_stack(),
            StaticAbility::TargetingThisCostsMore {
                casters: Who::Any,
                amount: 2,
            },
        ))
        .spell(vec![TargetSpec::any_target()], Effect::damage(1, 0))
}

/// Rules 113.6g / 601.2f: a static ability of a spell that says it works on
/// the stack taxes the spells that target that spell, and only those.
#[test]
fn rule_113_6g_a_spell_on_the_stack_taxes_what_targets_it() {
    for (with_static, mana, allowed) in [(true, 2, false), (true, 3, true), (false, 1, true)] {
        let spell = if with_static { torch() } else { shock() };
        let name = spell.name.clone();
        let s = Scenario::new()
            .card_in_hand(P0, spell)
            .card_in_hand(P0, counterspell())
            .mana(P0, ManaType::Blue, mana)
            .build();
        let spell = s.find_in_hand_named(P0, &name).unwrap();
        let s = cast_from(&s, P0, spell, vec![Target::Player(P1)], Payment::default()).unwrap();
        let mtg_engine::stack::StackSource::Spell(on_stack) = s.stack.last().unwrap().source else {
            panic!("a spell is on the stack");
        };
        let counter = s.find_in_hand_named(P0, "Counter").unwrap();
        let answer = cast_from(
            &s,
            P0,
            counter,
            vec![Target::Object(on_stack)],
            Payment::from_pool(),
        );
        assert_eq!(answer.is_ok(), allowed, "{name} with {mana} mana");
    }
}

/// "This spell deals 1 damage to each creature. As long as this spell is on
/// the stack, each creature has '{T}: Prevent the next 1 damage that would
/// be dealt to this creature by [the spell] this turn.'"
fn lava() -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-lava"), "Lava", "{0}")
        .with_ability(Ability::as_long_as(
            Condition::this_spell_on_the_stack(),
            StaticAbility::GrantAbility {
                filter: ObjectFilter::creature(),
                ability: Box::new(Ability::activated(
                    vec![Cost::Tap],
                    vec![],
                    DamageShield::to(DamageTo::Each(ObjectFilter::attached_self()))
                        .next(Amount::Fixed(1))
                        .from(Objects::Matching(ObjectFilter::spell().granting_source()))
                        .effect(),
                )),
            },
        ))
        .spell(
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(ObjectFilter::creature()),
                amount: Amount::Fixed(1),
            },
        )
}

/// Rules 113.6g / 611.3a: a spell on the stack gives creatures an ability
/// while it's there; the ability names that spell (201.5a), so it prevents
/// that spell's damage and no other's.
#[test]
fn rule_113_6g_a_spell_on_the_stack_gives_creatures_an_ability() {
    for other_source in [false, true] {
        let s = Scenario::new()
            .card_in_hand(P0, lava())
            .card_in_hand(P0, shock())
            .battlefield(P0, &[GRIZZLY_BEARS])
            .build();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        assert!(s.characteristics(bears).unwrap().abilities.is_empty());
        let spell = s.find_in_hand_named(P0, "Lava").unwrap();
        let s = cast_from(&s, P0, spell, vec![], Payment::default()).unwrap();
        assert_eq!(s.characteristics(bears).unwrap().abilities.len(), 1);
        let s = activate(&s, P0, bears, 0, vec![], Payment::default()).unwrap();
        let s = resolve_top(&s);
        let s = if other_source {
            // Shock's damage isn't the spell's: it isn't prevented.
            let shock = s.find_in_hand_named(P0, "Shock").unwrap();
            let s = cast_from(
                &s,
                P0,
                shock,
                vec![Target::Object(bears)],
                Payment::default(),
            )
            .unwrap();
            resolve_top(&s)
        } else {
            resolve_top(&s)
        };
        assert_eq!(s.object(bears).is_none(), other_source);
        if !other_source {
            // Gone from the stack, it gives nothing.
            assert_eq!(s.object(bears).unwrap().damage, 0);
            assert!(s.characteristics(bears).unwrap().abilities.is_empty());
        }
    }
}

/// Rules 113.6g / 608.2n: a resolving spell is on the stack until it has
/// finished, so what its static ability says of it there still applies as
/// it would be put into the graveyard.
#[test]
fn rule_113_6g_a_resolving_spells_static_ability_still_works() {
    let echo = CardDefinition::sorcery(OracleId::new("test-echo"), "Echo", "{0}")
        .with_ability(Ability::as_long_as(
            Condition::this_spell_on_the_stack(),
            StaticAbility::Replace {
                event: ProposedEvent::PutIntoGraveyard {
                    what: ObjectFilter::spell().this(),
                },
                instead: Instead::Exile,
            },
        ))
        .spell(vec![], Effect::gain_life(1));
    let s = Scenario::new().card_in_hand(P0, echo).build();
    let spell = s.find_in_hand_named(P0, "Echo").unwrap();
    let s = resolve_top(&cast_from(&s, P0, spell, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).life, 21);
    assert_eq!(exiled_owned_by(&s, P0).len(), 1);
}

/// Rules 608.2n / 614.1a / 113.6g: "if this spell would be put into a
/// graveyard, exile it instead", said of the spell on the stack, replaces
/// that once, resolved or countered.
#[test]
fn a_spells_own_replacement_applies_as_it_finishes_resolving() {
    let fleeting = CardDefinition::instant(OracleId::new("test-fleeting"), "Fleeting", "{0}")
        .with_ability(Ability::Static(StaticAbility::Conditional {
            condition: Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::spell(),
            },
            ability: Box::new(StaticAbility::Replace {
                event: ProposedEvent::PutIntoGraveyard {
                    what: ObjectFilter::spell().this(),
                },
                instead: Instead::Exile,
            }),
        }))
        .spell(vec![], Effect::gain_life(1));
    let counter = CardDefinition::instant(OracleId::new("test-counter"), "Counter", "{0}")
        .spell(vec![TargetSpec::spell()], Effect::counter(0));
    let s = Scenario::new()
        .card_in_hand(P0, fleeting)
        .card_in_hand(P0, counter)
        .build();
    let find = |s: &GameState, name| s.find_in_hand_named(P0, name).unwrap();
    let spell = find(&s, "Fleeting");
    let cast = cast_from(&s, P0, spell, vec![], Payment::default()).unwrap();
    let resolved = resolve_top(&cast);
    assert_eq!(resolved.player(P0).life, 21);
    assert_eq!(exiled_owned_by(&resolved, P0).len(), 1);
    let at = vec![Target::Object(cast.stack[0].source_object())];
    let countered = cast_from(&cast, P0, find(&cast, "Counter"), at, Payment::default()).unwrap();
    let countered = resolve_top(&countered);
    assert_eq!(countered.player(P0).life, 20);
    assert_eq!(exiled_owned_by(&countered, P0).len(), 1);
}
