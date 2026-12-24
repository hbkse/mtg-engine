use crate::helpers::*;
use crate::ids::CLOUDSCULPT_TECHNICIAN;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Cloudsculpt Technician: Flying
// As long as you control an artifact, this creature gets +1/+0.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CLOUDSCULPT_TECHNICIAN,
        "Cloudsculpt Technician",
        "{2}{U}",
        &["Jellyfish", "Artificer"],
        1,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::as_long_as(
        control_at_least(
            ObjectFilter::permanent()
                .with_type(CardType::Artifact)
                .you_control(),
            1,
        ),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(0),
        },
    ))
}
