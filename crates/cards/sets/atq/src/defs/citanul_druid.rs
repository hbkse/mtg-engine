use crate::helpers::*;
use crate::ids::CITANUL_DRUID;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Citanul Druid: Whenever an opponent casts an artifact spell, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CITANUL_DRUID,
        "Citanul Druid",
        "{1}{G}",
        &["Human", "Druid"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(
                Who::Opponent,
                ObjectFilter::spell().with_type(CardType::Artifact),
            ),
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text(
            "Whenever an opponent casts an artifact spell, put a +1/+1 counter on this creature.",
        ),
    )
}
