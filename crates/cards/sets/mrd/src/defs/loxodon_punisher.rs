use crate::helpers::*;
use crate::ids::LOXODON_PUNISHER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::Predicate;

// Loxodon Punisher: This creature gets +2/+2 for each Equipment attached to it.
pub fn card() -> CardDefinition {
    // "+2/+2 for each Equipment attached to it".
    let twice = || {
        Amount::Scaled(
            Box::new(count(ObjectFilter::permanent().subtype("Equipment").with(
                Predicate::AttachedTo(Box::new(ObjectFilter::attached_self())),
            ))),
            2,
        )
    };
    CardDefinition::creature(
        LOXODON_PUNISHER,
        "Loxodon Punisher",
        "{3}{W}",
        &["Elephant", "Soldier"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: twice(),
        toughness: twice(),
    }))
}
