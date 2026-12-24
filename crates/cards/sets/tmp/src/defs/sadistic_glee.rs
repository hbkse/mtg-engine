use crate::helpers::*;
use crate::ids::SADISTIC_GLEE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Sadistic Glee: Enchant creature
// Whenever a creature dies, put a +1/+1 counter on enchanted creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SADISTIC_GLEE,
        "Sadistic Glee",
        "{B}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature()),
            vec![],
            plus_one_counter(Objects::Attached),
        )
        .with_text("Whenever a creature dies, put a +1/+1 counter on enchanted creature."),
    )
}
