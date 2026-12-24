use crate::helpers::*;
use crate::ids::FOUNTAINPORT_BELL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Fountainport Bell: When this artifact enters, you may search your library for a basic land card, reveal it, then shuffle and put that card on top.
// {1}, Sacrifice this artifact: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(FOUNTAINPORT_BELL, "Fountainport Bell", "{1}")
        .with_ability(
            Ability::when_enters(Effect::Optional {
                effect: Box::new(Effect::search_library(ObjectFilter::basic_land_card_in_library(), 1, CardDestination::TopOfLibrary)),
            })
            .with_text("When this artifact enters, you may search your library for a basic land card, reveal it, then shuffle and put that card on top."),
        )
        .with_ability(
            Ability::activated(vec![mana("{1}"), Cost::SacrificeThis], vec![], Effect::draw(1))
                .with_text("{1}, Sacrifice this artifact: Draw a card."),
        )
}
