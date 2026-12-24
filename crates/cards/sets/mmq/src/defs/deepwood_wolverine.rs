use crate::ids::DEEPWOOD_WOLVERINE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Deepwood Wolverine: Whenever this creature becomes blocked, it gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEEPWOOD_WOLVERINE,
        "Deepwood Wolverine",
        "{G}",
        &["Wolverine"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::BecomesBlocked {
                what: ObjectFilter::attached_self(),
                each_creature: false,
                by: None,
            },
            vec![],
            Effect::pump_self(2, 0),
        )
        .with_text("Whenever this creature becomes blocked, it gets +2/+0 until end of turn."),
    )
}
