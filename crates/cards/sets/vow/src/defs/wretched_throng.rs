use crate::ids::WRETCHED_THRONG;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Wretched Throng: When this creature dies, you may search your library for a card named Wretched Throng, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WRETCHED_THRONG,
        "Wretched Throng",
        "{1}{U}",
        &["Zombie", "Horror"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::attached_self()),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::search_library(
                    ObjectFilter::card_in_library().named("Wretched Throng"),
                    1,
                    CardDestination::Hand,
                )),
            },
        )
        .with_text("When this creature dies, you may search your library for a card named Wretched Throng, reveal it, put it into your hand, then shuffle."),
    )
}
