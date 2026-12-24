use crate::ids::RABID_WOLVERINES;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Rabid Wolverines: Whenever this creature becomes blocked by a creature, this creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RABID_WOLVERINES,
        "Rabid Wolverines",
        "{3}{G}{G}",
        &["Wolverine"],
        4,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::BecomesBlocked {
                what: ObjectFilter::attached_self(),
                each_creature: true,
                by: None,
            },
            vec![],
            Effect::pump_self(1, 1),
        )
        .with_text("Whenever this creature becomes blocked by a creature, this creature gets +1/+1 until end of turn."),
    )
}
