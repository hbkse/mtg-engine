use crate::helpers::*;
use crate::ids::ICHOR_SYNTHESIZER;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Ichor Synthesizer: Whenever you cast a noncreature spell, put an oil counter on this creature.
// As long as this creature has four or more oil counters on it, it gets +2/+0 and can't be blocked.
pub fn card() -> CardDefinition {
    let four_oil = || Condition::AmountAtLeast {
        amount: Amount::Quantity {
            of: Objects::This,
            what: Quantity::Counters(oil()),
        },
        n: 4,
    };
    CardDefinition::creature(
        ICHOR_SYNTHESIZER,
        "Ichor Synthesizer",
        "{1}{U}",
        &["Phyrexian", "Wizard"],
        1,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(noncreature_spell()),
            vec![],
            put_counters(Objects::This, oil(), 1),
        )
        .with_text("Whenever you cast a noncreature spell, put an oil counter on this creature."),
    )
    .with_ability(self_static(
        four_oil(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(0),
        },
    ))
    .with_ability(self_static(
        four_oil(),
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBeBlocked,
        },
    ))
}
