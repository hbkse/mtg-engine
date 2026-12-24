use crate::ids::FOLK_OF_AN_HAVVA;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Folk of An-Havva: Whenever this creature blocks, it gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FOLK_OF_AN_HAVVA,
        "Folk of An-Havva",
        "{G}",
        &["Human"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::Blocks {
                what: ObjectFilter::attached_self(),
                each_creature: false,
                blocked: None,
            },
            vec![],
            Effect::pump_self(2, 0),
        )
        .with_text("Whenever this creature blocks, it gets +2/+0 until end of turn."),
    )
}
