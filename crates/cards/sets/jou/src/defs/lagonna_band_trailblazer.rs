use crate::helpers::*;
use crate::ids::LAGONNA_BAND_TRAILBLAZER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Lagonna-Band Trailblazer: Heroic — Whenever you cast a spell that targets this creature, put a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LAGONNA_BAND_TRAILBLAZER,
        "Lagonna-Band Trailblazer",
        "{W}",
        &["Centaur", "Scout"],
        0,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().targeting_source()),
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("Heroic — Whenever you cast a spell that targets this creature, put a +1/+1 counter on it."),
    )
}
