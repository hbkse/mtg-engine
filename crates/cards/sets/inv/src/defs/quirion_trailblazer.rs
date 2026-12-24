use crate::ids::QUIRION_TRAILBLAZER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Quirion Trailblazer: When this creature enters, you may search your library for a basic land card, put that card onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(QUIRION_TRAILBLAZER, "Quirion Trailblazer", "{3}{G}", &["Elf", "Scout"], 1, 2).with_ability(
        Ability::when_enters(Effect::Optional {
            effect: Box::new(Effect::search_library(ObjectFilter::basic_land_card_in_library(), 1, CardDestination::BattlefieldTapped)),
        })
        .with_text("When this creature enters, you may search your library for a basic land card, put that card onto the battlefield tapped, then shuffle."),
    )
}
