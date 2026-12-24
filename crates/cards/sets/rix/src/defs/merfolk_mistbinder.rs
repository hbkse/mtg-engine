use crate::ids::MERFOLK_MISTBINDER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Merfolk Mistbinder: Other Merfolk you control get +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MERFOLK_MISTBINDER,
        "Merfolk Mistbinder",
        "{G}{U}",
        &["Merfolk", "Shaman"],
        2,
        2,
    )
    .with_ability(Ability::anthem(
        ObjectFilter::permanent()
            .subtype("Merfolk")
            .you_control()
            .other(),
        1,
        1,
    ))
}
