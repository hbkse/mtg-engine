use crate::helpers::*;
use crate::ids::HORDE_OF_BOGGARTS;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Horde of Boggarts: Menace (This creature can't be blocked except by two or more creatures.)
// Horde of Boggarts's power and toughness are each equal to the number of red permanents you control.
pub fn card() -> CardDefinition {
    let red = || count(ObjectFilter::permanent().color(Color::Red).you_control());
    CardDefinition::creature(
        HORDE_OF_BOGGARTS,
        "Horde of Boggarts",
        "{3}{R}",
        &["Goblin"],
        0,
        0,
    )
    .star_pt(true, true)
    .with_keywords(&[Keyword::Menace])
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: red(),
            toughness: red(),
        },
    ))
}
