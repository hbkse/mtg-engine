use crate::helpers::*;
use crate::ids::GLISTENER_SEER;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::ObjectFilter;

// Glistener Seer: This creature enters with three oil counters on it.
// {T}, Remove an oil counter from this creature: Scry 1. (Look at the top card of your library. You may put that card on the bottom.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GLISTENER_SEER,
        "Glistener Seer",
        "{U}",
        &["Phyrexian", "Advisor"],
        0,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: oil(),
        count: Amount::Fixed(3),
        condition: None,
    }))
    .with_ability(
        Ability::activated(
            vec![
                Cost::Tap,
                Cost::RemoveCounters {
                    counter: oil(),
                    count: 1,
                },
            ],
            vec![],
            Effect::scry(1),
        )
        .with_text("{T}, Remove an oil counter from this creature: Scry 1."),
    )
}
