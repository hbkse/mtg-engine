use crate::ids::OLD_THRUSH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Old Thrush: Flying
// When this creature enters, you gain 2 life. You may search your library for a basic land card, reveal it, then shuffle and put that card on top.
pub fn card() -> CardDefinition {
    CardDefinition::creature(OLD_THRUSH, "Old Thrush", "{2}", &["Bird"], 1, 2)
        .with_keywords(&[Flying])
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::gain_life(2),
                Effect::Optional {
                    effect: Box::new(Effect::search_library(ObjectFilter::basic_land_card_in_library(), 1, CardDestination::TopOfLibrary)),
                },
            ]))
            .with_text("When this creature enters, you gain 2 life. You may search your library for a basic land card, reveal it, then shuffle and put that card on top."),
        )
}
