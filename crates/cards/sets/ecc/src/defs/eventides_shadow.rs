use crate::ids::EVENTIDES_SHADOW;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Eventide's Shadow: Remove any number of counters from among permanents on the battlefield. You draw cards and lose life equal to the number of counters removed this way.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(EVENTIDES_SHADOW, "Eventide's Shadow", "{4}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::remove_counters_from_among(Objects::Matching(ObjectFilter::permanent()), None)
                .named("removed"),
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::named("removed"),
            },
            Effect::LoseLife {
                player: PlayerRef::Controller,
                amount: Amount::named("removed"),
            },
        ]),
    )
}
