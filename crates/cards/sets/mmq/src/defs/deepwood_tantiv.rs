use crate::ids::DEEPWOOD_TANTIV;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Deepwood Tantiv: Whenever this creature becomes blocked, you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEEPWOOD_TANTIV,
        "Deepwood Tantiv",
        "{4}{G}",
        &["Beast"],
        2,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::BecomesBlocked {
                what: ObjectFilter::attached_self(),
                each_creature: false,
                by: None,
            },
            vec![],
            Effect::gain_life(2),
        )
        .with_text("Whenever this creature becomes blocked, you gain 2 life."),
    )
}
