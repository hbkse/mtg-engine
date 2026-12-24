use crate::ids::WANDERBRINE_PREACHER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Wanderbrine Preacher: Whenever this creature becomes tapped, you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WANDERBRINE_PREACHER,
        "Wanderbrine Preacher",
        "{1}{W}",
        &["Merfolk", "Cleric"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::becomes_tapped(ObjectFilter::attached_self()),
            vec![],
            Effect::gain_life(2),
        )
        .with_text("Whenever this creature becomes tapped, you gain 2 life."),
    )
}
