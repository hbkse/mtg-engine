use crate::helpers::*;
use crate::ids::MOLIMO_MARO_SORCERER;
use mtg_engine_core::ability::{Ability, Keyword::Trample, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Molimo, Maro-Sorcerer: Trample (This creature can deal excess combat damage to the player or planeswalker it's attacking.)
// Molimo's power and toughness are each equal to the number of lands you control.
pub fn card() -> CardDefinition {
    let lands = || {
        count(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
        )
    };
    CardDefinition::creature(
        MOLIMO_MARO_SORCERER,
        "Molimo, Maro-Sorcerer",
        "{4}{G}{G}{G}",
        &["Elemental", "Sorcerer"],
        0,
        0,
    )
    .legendary()
    .star_pt(true, true)
    .with_keywords(&[Trample])
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: lands(),
            toughness: lands(),
        },
    ))
}
