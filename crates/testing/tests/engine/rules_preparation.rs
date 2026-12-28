//! Preparation cards (rule 723): becoming prepared, the copy of the
//! prepare spell in exile and who may cast it. Reality Fracture's cards are
//! the vehicle.

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

/// Rule 723.3c: only the prepared permanent's controller may cast the copy
/// of its prepare spell, and the copy stays in exile only while that
/// permanent is on the battlefield and prepared; casting it from exile
/// doesn't lift a sorcery's timing (rule 307.1).
#[test]
fn a_prepared_copy_leaves_with_its_permanent_and_obeys_sorcery_timing() {
    // A sorcery copy follows sorcery timing (rule 307.1).
    let upkeep = Scenario::new()
        .battlefield(P0, &[EMERGENCY_PHYTOMEDIC_SEED_SUTURE])
        .prepared(P0, &EMERGENCY_PHYTOMEDIC_SEED_SUTURE)
        .mana(P0, ManaType::Green, 1)
        .step(Step::Upkeep)
        .build();
    let m = upkeep
        .find_on_battlefield(P0, &EMERGENCY_PHYTOMEDIC_SEED_SUTURE)
        .unwrap();
    assert_eq!(
        cast_prepared(
            &upkeep,
            P0,
            m,
            vec![Target::Object(m)],
            Payment::from_pool()
        )
        .unwrap_err(),
        InvalidAction::SorceryTiming
    );

    // Only the prepared permanent's controller may cast the copy (723.3c):
    // an instant copy, with its opponent holding priority.
    let s = Scenario::new()
        .battlefield(P0, &[BLOODLINE_RECOLLECTOR_ANCESTRAL_CRAVING])
        .prepared(P0, &BLOODLINE_RECOLLECTOR_ANCESTRAL_CRAVING)
        .mana(P1, ManaType::Black, 1)
        .build();
    let rec = s
        .find_on_battlefield(P0, &BLOODLINE_RECOLLECTOR_ANCESTRAL_CRAVING)
        .unwrap();
    let copy = prepared_copy(&s, rec);
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    assert_eq!(s.priority, Some(P1));
    assert_eq!(
        cast_from(&s, P1, copy, vec![Target::Player(P1)], Payment::from_pool()).unwrap_err(),
        InvalidAction::WrongZone { object: copy }
    );

    // Rule 723.3c: the copy stays only while the permanent is on the
    // battlefield and prepared.
    let bounce = CardDefinition::instant(OracleId::new("test-bounce"), "Test Bounce", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::ReturnToHand(Objects::Target(0)),
    );
    let s = Scenario::new()
        .battlefield(P0, &[EMERGENCY_PHYTOMEDIC_SEED_SUTURE])
        .prepared(P0, &EMERGENCY_PHYTOMEDIC_SEED_SUTURE)
        .card_in_hand(P0, bounce)
        .build();
    let medic = s
        .find_on_battlefield(P0, &EMERGENCY_PHYTOMEDIC_SEED_SUTURE)
        .unwrap();
    let copy = prepared_copy(&s, medic);
    let card = s.find_in_hand_named(P0, "Test Bounce").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(medic)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(
        s.find_in_hand(P0, &EMERGENCY_PHYTOMEDIC_SEED_SUTURE)
            .is_some()
    );
    assert!(s.object(copy).is_none(), "the copy ceased to exist");
    assert!(s.exile.is_empty());
}

/// Rule 723.3a: a permanent can't become prepared unless it has a prepare
/// spell, nor if it's already prepared (so no second copy is created in
/// exile, 723.3c).
#[test]
fn a_permanent_without_a_prepare_spell_or_already_prepared_doesnt_become_prepared() {
    // Rule 723.3a, through Hexhaven Dueling Arena's "{4}, {T}: Target
    // creature becomes prepared."
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                HEXHAVEN_DUELING_ARENA,
                BEAR_CUB,
                EMERGENCY_PHYTOMEDIC_SEED_SUTURE,
            ],
        )
        .prepared(P0, &EMERGENCY_PHYTOMEDIC_SEED_SUTURE)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let arena = s.find_on_battlefield(P0, &HEXHAVEN_DUELING_ARENA).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let medic = s
        .find_on_battlefield(P0, &EMERGENCY_PHYTOMEDIC_SEED_SUTURE)
        .unwrap();
    let copy = prepared_copy(&s, medic);
    let s1 = resolve_top(
        &activate(
            &s,
            P0,
            arena,
            2,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(!is_prepared(&s1, bear), "no prepare spell");
    let s2 = resolve_top(
        &activate(
            &s,
            P0,
            arena,
            2,
            vec![Target::Object(medic)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(
        s2.object(medic).unwrap().prepared,
        Some(copy),
        "no second copy"
    );
    assert_eq!(s2.exile.len(), 1);
}

/// Rules 608.2h / 113.7a / 704.5e: "whenever you cast an instant or
/// sorcery spell, ... if [one or more] mana was spent to cast that spell"
/// (Thunderdrum Soloist's opus) reads the spell as it last existed when it
/// has left the stack: also a prepared copy that was countered and so
/// ceased to exist, like a card that was countered.
#[test]
fn a_countered_prepared_copy_keeps_its_last_known_mana_spent() {
    let spent = Condition::AmountAtLeast {
        amount: Amount::Quantity {
            of: Objects::Triggering,
            what: Quantity::ManaSpentToCast,
        },
        n: 1,
    };
    let opus = CardDefinition::enchantment(OracleId::new("test-opus"), "Test Opus", "{0}")
        .with_ability(
            Ability::triggered(
                Trigger::you_cast(ObjectFilter::spell().with_type(CardType::Instant)),
                vec![],
                Effect::if_else(spent, Effect::gain_life(3), Effect::gain_life(1)),
            )
            .with_text("Whenever you cast an instant spell, you gain 1 life."),
        );
    let s = Scenario::new()
        .permanent(P0, opus)
        .battlefield(P0, &[BLOODLINE_RECOLLECTOR_ANCESTRAL_CRAVING])
        .prepared(P0, &BLOODLINE_RECOLLECTOR_ANCESTRAL_CRAVING)
        .hand(P1, &[COUNTERSPELL])
        .library(P0, &[FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Black, 1)
        .mana(P1, ManaType::Blue, 2)
        .build();
    let rec = s
        .find_on_battlefield(P0, &BLOODLINE_RECOLLECTOR_ANCESTRAL_CRAVING)
        .unwrap();
    let s = cast_prepared(&s, P0, rec, vec![Target::Player(P1)], Payment::from_pool()).unwrap();
    assert_eq!(s.stack.len(), 2, "the copy and the trigger");
    let spell = s
        .stack
        .iter()
        .find_map(|e| match e.source {
            mtg_engine::stack::StackSource::Spell(id) => Some(id),
            _ => None,
        })
        .unwrap();
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    let s = cast(
        &s,
        P1,
        &COUNTERSPELL,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 1, "the copy was countered");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 23, "one mana was spent on it");
}

/// Rules 723.3c / 601.2a: the copy of a prepare spell is on the stack before
/// its costs are paid, so it's cast even as they give up the permanent it's
/// a copy from: sacrificed for its casualty (702.153a), or for mana.
#[test]
fn a_prepared_permanent_can_be_given_up_to_cast_its_spell() {
    let altar = CardDefinition::artifact(OracleId::new("test-altar"), "Altar", "{0}").with_ability(
        Ability::mana_ability(
            vec![Cost::SacrificeMatching(
                ObjectFilter::creature().you_control(),
            )],
            Effect::produce(ManaProduce::Fixed(vec![ManaType::Black])),
        ),
    );
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                SILVERQUILL_THE_DISPUTANT,
                BLOODLINE_RECOLLECTOR_ANCESTRAL_CRAVING,
            ],
        )
        .permanent(P0, altar)
        .unknown_library(P1, 7)
        .prepared(P0, &BLOODLINE_RECOLLECTOR_ANCESTRAL_CRAVING)
        .mana(P0, ManaType::Black, 1)
        .build();
    let rec = s
        .find_on_battlefield(P0, &BLOODLINE_RECOLLECTOR_ANCESTRAL_CRAVING)
        .unwrap();
    let altar = s.find_on_battlefield_named(P0, "Altar").unwrap();
    let casualty = Payment {
        additional: vec![AdditionalCost::Casualty(rec)],
        ..Payment::from_pool()
    };
    let mana = Payment {
        mana_sources: vec![
            ManaSource::new(altar, 0, None).paying(vec![AdditionalCost::Sacrifice(rec)]),
        ],
        ..Payment::default()
    };
    for (payment, on_stack) in [(casualty, 2_i32), (mana, 1)] {
        let s = cast_prepared(&s, P0, rec, vec![Target::Player(P1)], payment).unwrap();
        assert!(s.object(rec).is_none(), "sacrificed");
        assert!(s.exile.is_empty(), "the copy is on the stack");
        assert_eq!(i32::try_from(s.stack.len()).unwrap(), on_stack);
        let mut s = resolve_stack(&s);
        if s.pending.is_some() {
            // The casualty copy's targets.
            s = resolve_stack(&choose_targets(&s, P0, vec![Target::Player(P1)]));
        }
        assert_eq!(s.player(P1).life, 20 - 3 * on_stack, "the copy resolves");
    }
}
