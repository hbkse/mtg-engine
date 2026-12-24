use crate::helpers::*;
use crate::ids::MARVIN_MURDEROUS_MIMIC;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Marvin, Murderous Mimic: Marvin has all activated abilities of creatures you control that don't have the same name as this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MARVIN_MURDEROUS_MIMIC,
        "Marvin, Murderous Mimic",
        "{2}",
        &["Toy"],
        2,
        2,
    )
    .legendary()
    .also_type(CardType::Artifact)
    // Rule 613.1f: an ability-adding effect.
    .with_ability(Ability::Static(StaticAbility::has_abilities_of(
        // Rule 201.2c: Marvin itself shares its own name.
        creatures_you_control()
            .other()
            .different_name_from(ObjectFilter::attached_self()),
        false,
    )))
}
