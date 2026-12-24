use crate::helpers::*;
use crate::ids::MULTANI_MARO_SORCERER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Multani, Maro-Sorcerer: Shroud (This creature can't be the target of spells or abilities.)
// Multani's power and toughness are each equal to the total number of cards in all players' hands.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MULTANI_MARO_SORCERER,
        "Multani, Maro-Sorcerer",
        "{4}{G}{G}",
        &["Elemental", "Sorcerer"],
        0,
        0,
    )
    .star_pt(true, true)
    .legendary()
    .with_keywords(&[Keyword::Shroud])
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: count(ObjectFilter::card_in_hand()),
            toughness: count(ObjectFilter::card_in_hand()),
        },
    ))
}
