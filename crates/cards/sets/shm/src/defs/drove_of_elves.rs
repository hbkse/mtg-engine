use crate::helpers::*;
use crate::ids::DROVE_OF_ELVES;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Drove of Elves: Hexproof
// Drove of Elves's power and toughness are each equal to the number of green permanents you control.
pub fn card() -> CardDefinition {
    let green = || count(ObjectFilter::permanent().color(Color::Green).you_control());
    CardDefinition::creature(DROVE_OF_ELVES, "Drove of Elves", "{3}{G}", &["Elf"], 0, 0)
        .star_pt(true, true)
        .with_keywords(&[Keyword::Hexproof])
        // Rule 604.3: a characteristic-defining ability.
        .with_ability(Ability::Static(
            StaticAbility::CharacteristicPowerToughness {
                power: green(),
                toughness: green(),
            },
        ))
}
