use crate::helpers::*;
use crate::ids::CROWD_OF_CINDERS;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Crowd of Cinders: Fear (This creature can't be blocked except by artifact creatures and/or black creatures.)
// Crowd of Cinders's power and toughness are each equal to the number of black permanents you control.
pub fn card() -> CardDefinition {
    let blacks = || count(ObjectFilter::permanent().color(Color::Black).you_control());
    CardDefinition::creature(
        CROWD_OF_CINDERS,
        "Crowd of Cinders",
        "{3}{B}",
        &["Elemental"],
        0,
        0,
    )
    .star_pt(true, true)
    .with_keywords(&[Keyword::Fear])
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: blacks(),
            toughness: blacks(),
        },
    ))
}
