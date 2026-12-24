use crate::helpers::*;
use crate::ids::FORCED_ADAPTATION;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Forced Adaptation: Enchant creature
// At the beginning of your upkeep, put a +1/+1 counter on enchanted creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        FORCED_ADAPTATION,
        "Forced Adaptation",
        "{G}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            plus_one_counter(Objects::Attached),
        )
        .with_text("At the beginning of your upkeep, put a +1/+1 counter on enchanted creature."),
    )
}
