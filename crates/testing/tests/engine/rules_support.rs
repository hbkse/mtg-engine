//! Support N (rule 701.41a): a +1/+1 counter on each of up to N (other)
//! target creatures.

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

/// "Support 2. Target creature gets +0/+3 until end of turn."
fn supporting_sorcery() -> CardDefinition {
    let mut targets = TargetSpec::support(2, false);
    targets.push(TargetSpec::creature().separate_word());
    CardDefinition::sorcery(OracleId::new("test-support"), "Test Support", "{0}").spell(
        targets,
        Effect::seq(vec![Effect::support(2), Effect::pump(2, 0, 3)]),
    )
}

/// Rule 701.41a: support on a spell puts the counters only on its support
/// targets, not on a later target; it may leave one unchosen; the same
/// creature can't be both of its targets (115.3).
#[test]
fn rule_701_41a_support_on_a_spell_counters_only_its_targets() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .battlefield(P1, &[BEAR_CUB])
        .card_in_hand(P0, supporting_sorcery())
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let card = s.find_in_hand_named(P0, "Test Support").unwrap();
    let cast_with = |targets: Vec<Target>| cast_from(&s, P0, card, targets, Payment::from_pool());
    let plus = |s: &GameState, id| s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne);
    let both = resolve_top(
        &cast_with(vec![
            Target::Object(bears),
            Target::Object(lions),
            Target::Object(cub),
        ])
        .unwrap(),
    );
    assert_eq!(
        (plus(&both, bears), plus(&both, lions), plus(&both, cub)),
        (1, 1, 0)
    );
    assert_eq!(both.characteristics(cub).unwrap().toughness, Some(5));
    let one = resolve_top(
        &cast_with(vec![
            Target::Object(bears),
            Target::Unchosen,
            Target::Object(cub),
        ])
        .unwrap(),
    );
    assert_eq!(
        (plus(&one, bears), plus(&one, lions), plus(&one, cub)),
        (1, 0, 0)
    );
    assert!(
        cast_with(vec![
            Target::Object(bears),
            Target::Object(bears),
            Target::Object(cub)
        ])
        .is_err(),
        "two different creatures"
    );
    // The later target may be one a support target chose (a new "target").
    let again = resolve_top(
        &cast_with(vec![
            Target::Object(bears),
            Target::Object(lions),
            Target::Object(bears),
        ])
        .unwrap(),
    );
    assert_eq!(plus(&again, bears), 1);
}

/// Rule 701.41a: support on a permanent ("when this creature enters,
/// support 2") targets only other creatures.
#[test]
fn rule_701_41a_support_on_a_permanent_targets_other_creatures() {
    let raptor = CardDefinition::creature(
        OracleId::new("test-supporter"),
        "Test Supporter",
        "{0}",
        &["Bird"],
        2,
        2,
    )
    .with_ability(Ability::support_on_enter(2));
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .card_in_hand(P0, raptor)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let card = s.find_in_hand_named(P0, "Test Supporter").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let me = s.find_on_battlefield_named(P0, "Test Supporter").unwrap();
    let s = match s.pending {
        Some(Decision::TriggerTargets { .. }) => {
            let refused = apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(me)],
                },
                &ApplyFlags::NONE,
            );
            assert!(refused.is_err(), "not itself");
            choose_targets(&s, P0, vec![Target::Object(bears)])
        }
        _ => s,
    };
    let s = resolve_top(&s);
    assert_eq!(
        s.object(bears)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
    assert_eq!(
        s.object(me).unwrap().counter(&CounterKind::PlusOnePlusOne),
        0
    );
}
