use crate::ids::WELKIN_HAWK;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Welkin Hawk: Flying
// When this creature dies, you may search your library for a card named Welkin Hawk, reveal that card, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WELKIN_HAWK, "Welkin Hawk", "{1}{W}", &["Bird"], 1, 1)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_dies(),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::search_library(
                        ObjectFilter::card_in_library().named("Welkin Hawk"),
                        1,
                        CardDestination::Hand,
                    )),
                },
            )
            .with_text("When this creature dies, you may search your library for a card named Welkin Hawk, reveal that card, put it into your hand, then shuffle."),
        )
}
