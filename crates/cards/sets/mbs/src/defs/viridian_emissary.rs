use crate::helpers::*;
use crate::ids::VIRIDIAN_EMISSARY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Viridian Emissary: When this creature dies, you may search your library for a basic land card, put it onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VIRIDIAN_EMISSARY,
        "Viridian Emissary",
        "{1}{G}",
        &["Phyrexian", "Elf", "Scout"],
        2,
        1,
    )
    .with_ability(
        Ability::when_dies(Effect::Optional {
            effect: Box::new(search_basic_lands(1, CardDestination::BattlefieldTapped)),
        })
        .with_text("When this creature dies, you may search your library for a basic land card, put it onto the battlefield tapped, then shuffle."),
    )
}
