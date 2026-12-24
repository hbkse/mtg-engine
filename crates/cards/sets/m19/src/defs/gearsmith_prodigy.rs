use crate::helpers::*;
use crate::ids::GEARSMITH_PRODIGY;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Gearsmith Prodigy: This creature gets +1/+0 as long as you control an artifact.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GEARSMITH_PRODIGY,
        "Gearsmith Prodigy",
        "{U}",
        &["Human", "Artificer"],
        1,
        2,
    )
    .with_ability(Ability::as_long_as(
        control_at_least(ObjectFilter::permanent().with_type(CardType::Artifact), 1),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(0),
        },
    ))
}
