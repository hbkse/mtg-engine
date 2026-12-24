use crate::helpers::*;
use crate::ids::FOUNDRY_SCREECHER;
use mtg_engine_core::ability::{Ability, Keyword::Flying, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Foundry Screecher: Flying
// This creature gets +1/+0 as long as you control an artifact.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FOUNDRY_SCREECHER,
        "Foundry Screecher",
        "{2}{B}",
        &["Bat"],
        2,
        1,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::as_long_as(
        control_at_least(ObjectFilter::permanent().with_type(CardType::Artifact), 1),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(0),
        },
    ))
}
