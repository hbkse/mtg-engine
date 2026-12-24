use crate::ids::MANAGORGER_HYDRA;
use mtg_engine_core::ability::{Ability, Keyword::Trample, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Managorger Hydra: Trample
// Whenever a player casts a spell, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MANAGORGER_HYDRA,
        "Managorger Hydra",
        "{2}{G}",
        &["Hydra"],
        1,
        1,
    )
    .with_keywords(&[Trample])
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::Any, ObjectFilter::spell()),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Whenever a player casts a spell, put a +1/+1 counter on this creature."),
    )
}
