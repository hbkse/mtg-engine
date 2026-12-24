use crate::ids::RELIC_SEEKER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Relic Seeker: Renown 1 (When this creature deals combat damage to a player, if it isn't renowned, put a +1/+1 counter on it and it becomes renowned.)
// When this creature becomes renowned, you may search your library for an Equipment card, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RELIC_SEEKER,
        "Relic Seeker",
        "{1}{W}",
        &["Human", "Soldier"],
        2,
        2,
    )
    .with_ability(Ability::renown(1))
    .with_ability(
        Ability::triggered(
            Trigger::becomes_renowned(ObjectFilter::attached_self()),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::search_library(ObjectFilter::card_in_library().subtype("Equipment"), 1, CardDestination::Hand)),
            },
        )
        .with_text("When this creature becomes renowned, you may search your library for an Equipment card, reveal it, put it into your hand, then shuffle."),
    )
}
