use crate::ids::GOBLIN_MATRON;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Goblin Matron: When this creature enters, you may search your library for a Goblin card, reveal that card, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GOBLIN_MATRON, "Goblin Matron", "{2}{R}", &["Goblin"], 1, 1)
        .with_ability(
            Ability::when_enters(Effect::Optional {
                effect: Box::new(Effect::search_library(ObjectFilter::card_in_library().subtype("Goblin"), 1, CardDestination::Hand)),
            })
            .with_text("When this creature enters, you may search your library for a Goblin card, reveal that card, put it into your hand, then shuffle."),
        )
}
