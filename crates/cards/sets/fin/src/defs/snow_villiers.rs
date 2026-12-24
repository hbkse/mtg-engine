use crate::helpers::*;
use crate::ids::SNOW_VILLIERS;
use mtg_engine_core::ability::{Ability, Keyword::Vigilance, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;

// Snow Villiers: Vigilance
// Snow Villiers's power is equal to the number of creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SNOW_VILLIERS,
        "Snow Villiers",
        "{2}{W}",
        &["Human", "Rebel", "Monk"],
        0,
        3,
    )
    .legendary()
    .star_pt(true, false)
    .with_keywords(&[Vigilance])
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: count(creatures_you_control()),
            toughness: Amount::Fixed(3),
        },
    ))
}
