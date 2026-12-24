use crate::helpers::*;
use crate::ids::SINISTER_POSSESSION;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{PlayerRef, That};
use mtg_engine_core::target::ObjectFilter;

// Sinister Possession: Enchant creature
// Whenever enchanted creature attacks or blocks, its controller loses 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SINISTER_POSSESSION,
        "Sinister Possession",
        "{B}",
        ObjectFilter::creature(),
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
            lose(2, PlayerRef::ControllerOf(That::Triggering)),
        )
        .with_text("Whenever enchanted creature attacks or blocks, its controller loses 2 life."),
    )
}
