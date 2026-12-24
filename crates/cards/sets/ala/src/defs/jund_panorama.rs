use crate::helpers::*;
use crate::ids::JUND_PANORAMA;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Jund Panorama: {T}: Add {C}.
// {1}, {T}, Sacrifice this land: Search your library for a basic Swamp, Mountain, or Forest card, put it onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::land(JUND_PANORAMA, "Jund Panorama")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::search_library(
                    ObjectFilter::basic_land_card_in_library()
                        .subtype("Swamp")
                        .subtype("Mountain")
                        .subtype("Forest"),
                    1,
                    CardDestination::BattlefieldTapped,
                ),
            )
            .with_text("{1}, {T}, Sacrifice this land: Search your library for a basic Swamp, Mountain, or Forest card, put it onto the battlefield tapped, then shuffle."),
        )
}
