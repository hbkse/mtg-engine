use crate::helpers::*;
use crate::ids::PRIMAL_COCOON;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Primal Cocoon: Enchant creature
// At the beginning of your upkeep, put a +1/+1 counter on enchanted creature.
// When enchanted creature attacks or blocks, sacrifice this Aura.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        PRIMAL_COCOON,
        "Primal Cocoon",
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
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::attacks(ObjectFilter::attached()),
                Trigger::Blocks {
                    what: ObjectFilter::attached(),
                    each_creature: false,
                    blocked: None,
                },
            ]),
            vec![],
            Effect::sacrifice(Objects::This),
        )
        .with_text("When enchanted creature attacks or blocks, sacrifice this Aura."),
    )
}
