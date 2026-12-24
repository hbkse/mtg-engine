use crate::helpers::*;
use crate::ids::CONTAMINATED_BOND;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{PlayerRef, That};
use mtg_engine_core::target::ObjectFilter;

// Contaminated Bond: Enchant creature
// Whenever enchanted creature attacks or blocks, its controller loses 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        CONTAMINATED_BOND,
        "Contaminated Bond",
        "{1}{B}",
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
            lose(3, PlayerRef::ControllerOf(That::Triggering)),
        )
        .with_text("Whenever enchanted creature attacks or blocks, its controller loses 3 life."),
    )
}
