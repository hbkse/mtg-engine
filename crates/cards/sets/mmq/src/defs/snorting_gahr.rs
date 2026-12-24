use crate::ids::SNORTING_GAHR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Snorting Gahr: Whenever this creature becomes blocked, it gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SNORTING_GAHR,
        "Snorting Gahr",
        "{2}{G}{G}",
        &["Rhino", "Beast"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::BecomesBlocked {
                what: ObjectFilter::attached_self(),
                each_creature: false,
                by: None,
            },
            vec![],
            Effect::pump_self(2, 2),
        )
        .with_text("Whenever this creature becomes blocked, it gets +2/+2 until end of turn."),
    )
}
