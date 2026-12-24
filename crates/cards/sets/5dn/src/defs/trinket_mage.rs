use crate::ids::TRINKET_MAGE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Trinket Mage: When this creature enters, you may search your library for an artifact card with mana value 1 or less, reveal that card, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TRINKET_MAGE,
        "Trinket Mage",
        "{2}{U}",
        &["Human", "Wizard"],
        2,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::Optional {
            effect: Box::new(Effect::search_library(
                ObjectFilter::card_in_library()
                    .with_type(CardType::Artifact)
                    .max_mana_value(1),
                1,
                CardDestination::Hand,
            )),
        })
        .with_text("When this creature enters, you may search your library for an artifact card with mana value 1 or less, reveal that card, put it into your hand, then shuffle."),
    )
}
