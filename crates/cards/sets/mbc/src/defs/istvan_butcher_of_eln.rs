use crate::helpers::*;
use crate::ids::ISTVAN_BUTCHER_OF_ELN;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Istvan, Butcher of Eln: Istvan attacks each combat if able.
// Prevent all damage that would be dealt to Istvan by creatures.
// Whenever a creature an opponent controls dies, put two +1/+1 counters on Istvan.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ISTVAN_BUTCHER_OF_ELN,
        "Istvan, Butcher of Eln",
        "{1}{B}{B}{B}",
        &["Human"],
        1,
        3,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::AttacksEachCombatIfAble,
    }))
    .with_ability(Ability::Static(StaticAbility::Prevent {
        then: None,
        combat: None,
        to: Some(ObjectFilter::attached_self()),
        from: Some(ObjectFilter::creature()),
        to_player: None,
        amount: Default::default(),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::dies(opponents_creature()),
            vec![],
            Effect::plus_one_counters_on_self(2),
        )
        .with_text(
            "Whenever a creature an opponent controls dies, put two +1/+1 counters on Istvan.",
        ),
    )
}
