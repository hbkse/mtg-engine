use crate::helpers::*;
use crate::ids::INVENTORS_APPRENTICE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Inventor's Apprentice: This creature gets +1/+1 as long as you control an artifact.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INVENTORS_APPRENTICE,
        "Inventor's Apprentice",
        "{R}",
        &["Human", "Artificer"],
        1,
        2,
    )
    .with_ability(Ability::as_long_as(
        control_at_least(ObjectFilter::permanent().with_type(CardType::Artifact), 1),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(1),
        },
    ))
}
