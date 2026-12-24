use crate::ids::SKYSHROUD_SENTINEL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Skyshroud Sentinel: When this creature enters, you may search your library for up to three cards named Skyshroud Sentinel, reveal them, put them into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SKYSHROUD_SENTINEL, "Skyshroud Sentinel", "{2}{G}", &["Elf"], 1, 1)
    .with_ability(
        Ability::when_enters(Effect::Optional {
            effect: Box::new(Effect::search_library(
                ObjectFilter::card_in_library().named("Skyshroud Sentinel"),
                3,
                CardDestination::Hand,
            )),
        })
        .with_text("When this creature enters, you may search your library for up to three cards named Skyshroud Sentinel, reveal them, put them into your hand, then shuffle."),
    )
}
