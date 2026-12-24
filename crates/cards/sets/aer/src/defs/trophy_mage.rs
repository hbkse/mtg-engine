use crate::ids::TROPHY_MAGE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Trophy Mage: When this creature enters, you may search your library for an artifact card with mana value 3, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TROPHY_MAGE,
        "Trophy Mage",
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
                    .mana_value(3),
                1,
                CardDestination::Hand,
            )),
        })
        .with_text("When this creature enters, you may search your library for an artifact card with mana value 3, reveal it, put it into your hand, then shuffle."),
    )
}
