use crate::ids::NESTING_WURM;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Nesting Wurm: Trample
// When this creature enters, you may search your library for up to three cards named Nesting Wurm, reveal them, put them into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(NESTING_WURM, "Nesting Wurm", "{4}{G}{G}", &["Wurm"], 4, 3)
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::when_enters(Effect::Optional {
            effect: Box::new(Effect::search_library(
                ObjectFilter::card_in_library().named("Nesting Wurm"),
                3,
                CardDestination::Hand,
            )),
        })
        .with_text("When this creature enters, you may search your library for up to three cards named Nesting Wurm, reveal them, put them into your hand, then shuffle."),
    )
}
