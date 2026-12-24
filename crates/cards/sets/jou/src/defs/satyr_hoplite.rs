use crate::helpers::*;
use crate::ids::SATYR_HOPLITE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Satyr Hoplite: Heroic — Whenever you cast a spell that targets this creature, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SATYR_HOPLITE, "Satyr Hoplite", "{R}", &["Satyr", "Soldier"], 1, 1)
        .with_ability(
            Ability::triggered(
                Trigger::casts(Who::You, ObjectFilter::spell().targeting_source()),
                vec![],
                plus_one_counter(Objects::This),
            )
            .with_text("Heroic — Whenever you cast a spell that targets this creature, put a +1/+1 counter on this creature."),
        )
}
