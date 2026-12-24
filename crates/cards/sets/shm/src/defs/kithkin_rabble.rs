use crate::helpers::*;
use crate::ids::KITHKIN_RABBLE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Kithkin Rabble: Vigilance
// Kithkin Rabble's power and toughness are each equal to the number of white permanents you control.
pub fn card() -> CardDefinition {
    let whites = || count(ObjectFilter::permanent().color(Color::White).you_control());
    CardDefinition::creature(
        KITHKIN_RABBLE,
        "Kithkin Rabble",
        "{3}{W}",
        &["Kithkin"],
        0,
        0,
    )
    .star_pt(true, true)
    .with_keywords(&[Keyword::Vigilance])
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: whites(),
            toughness: whites(),
        },
    ))
}
