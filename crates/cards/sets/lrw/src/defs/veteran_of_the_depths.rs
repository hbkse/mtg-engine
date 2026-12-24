use crate::helpers::*;
use crate::ids::VETERAN_OF_THE_DEPTHS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Veteran of the Depths: Whenever this creature becomes tapped, you may put a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VETERAN_OF_THE_DEPTHS,
        "Veteran of the Depths",
        "{3}{W}",
        &["Merfolk", "Soldier"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::becomes_tapped(ObjectFilter::attached_self()),
            vec![],
            Effect::Optional {
                effect: Box::new(plus_one_counter(Objects::This)),
            },
        )
        .with_text("Whenever this creature becomes tapped, you may put a +1/+1 counter on it."),
    )
}
