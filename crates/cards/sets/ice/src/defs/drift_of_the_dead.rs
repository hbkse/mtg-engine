use crate::helpers::ice_age::snow_land;
use crate::helpers::*;
use crate::ids::DRIFT_OF_THE_DEAD;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;

// Drift of the Dead: Defender (This creature can't attack.)
// Drift of the Dead's power and toughness are each equal to the number of snow lands you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DRIFT_OF_THE_DEAD,
        "Drift of the Dead",
        "{3}{B}",
        &["Wall"],
        0,
        0,
    )
    .star_pt(true, true)
    .with_keywords(&[Keyword::Defender])
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: count(snow_land().you_control()),
            toughness: count(snow_land().you_control()),
        },
    ))
}
