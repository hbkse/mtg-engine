use crate::helpers::*;
use crate::ids::WATCHFUL_BLISTERZOA;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Watchful Blisterzoa: Flying
// This creature enters with an oil counter on it.
// When this creature dies, draw cards equal to the number of oil counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WATCHFUL_BLISTERZOA,
        "Watchful Blisterzoa",
        "{4}{U}{U}",
        &["Phyrexian", "Jellyfish"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: oil(),
        count: Amount::Fixed(1),
        condition: None,
    }))
    .with_ability(
        // Rule 603.10a: the counters it had as it last existed.
        Ability::when_dies(Effect::DrawCards {
            player: PlayerRef::Controller,
            count: Amount::Quantity {
                of: Objects::This,
                what: Quantity::Counters(oil()),
            },
        })
        .with_text(
            "When this creature dies, draw cards equal to the number of oil counters on it.",
        ),
    )
}
