use crate::helpers::*;
use crate::ids::CEPHALOPOD_SENTRY;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Amount;

// Cephalopod Sentry: Flying
// Cephalopod Sentry's power is equal to the number of artifacts you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CEPHALOPOD_SENTRY,
        "Cephalopod Sentry",
        "{2}{W}{U}",
        &["Phyrexian", "Squid"],
        0,
        5,
    )
    .also_type(CardType::Artifact)
    .star_pt(true, false)
    .with_keywords(&[Keyword::Flying])
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: artifacts_you_control(),
            toughness: Amount::Fixed(5),
        },
    ))
}
