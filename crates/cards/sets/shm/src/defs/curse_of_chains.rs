use crate::ids::CURSE_OF_CHAINS;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Curse of Chains: Enchant creature
// At the beginning of each upkeep, tap enchanted creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        CURSE_OF_CHAINS,
        "Curse of Chains",
        "{1}{W/U}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::Upkeep, Who::Any),
            vec![],
            Effect::Tap(Objects::Attached),
        )
        .with_text("At the beginning of each upkeep, tap enchanted creature."),
    )
}
