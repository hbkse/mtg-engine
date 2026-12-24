use crate::helpers::*;
use crate::ids::ORIQ_LOREMAGE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Oriq Loremage: {T}: Search your library for a card, put it into your graveyard, then shuffle. If it's an instant or sorcery card, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ORIQ_LOREMAGE,
        "Oriq Loremage",
        "{2}{B}{B}",
        &["Human", "Warlock"],
        3,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::seq(vec![
                Effect::search_library(
                    ObjectFilter::card_in_library(),
                    1,
                    CardDestination::Graveyard,
                ).named("found"),
                Effect::when(
                    Condition::Matches {
                        what: Objects::named("found"),
                        filter: ObjectFilter::in_zone(FilterZone::Any)
                            .any_type(&[CardType::Instant, CardType::Sorcery]),
                    },
                    plus_one_counter(Objects::This),
                ),
            ]),
        )
        .with_text("{T}: Search your library for a card, put it into your graveyard, then shuffle. If it's an instant or sorcery card, put a +1/+1 counter on this creature."),
    )
}
