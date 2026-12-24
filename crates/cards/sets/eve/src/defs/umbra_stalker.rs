use crate::helpers::*;
use crate::ids::UMBRA_STALKER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Umbra Stalker: Chroma — Umbra Stalker's power and toughness are each equal to the number of black mana symbols in the mana costs of cards in your graveyard.
pub fn card() -> CardDefinition {
    let symbols = || {
        chroma(
            Color::Black,
            ObjectFilter::card_in_graveyard().you_control(),
        )
    };
    CardDefinition::creature(
        UMBRA_STALKER,
        "Umbra Stalker",
        "{4}{B}{B}{B}",
        &["Elemental"],
        0,
        0,
    )
    .star_pt(true, true)
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: symbols(),
            toughness: symbols(),
        },
    ))
}
