use crate::ids::SHU_DEFENDER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Shu Defender: Whenever this creature blocks, it gets +0/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHU_DEFENDER,
        "Shu Defender",
        "{2}{W}",
        &["Human", "Soldier"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::Blocks {
                what: ObjectFilter::attached_self(),
                each_creature: false,
                blocked: None,
            },
            vec![],
            Effect::pump_self(0, 2),
        )
        .with_text("Whenever this creature blocks, it gets +0/+2 until end of turn."),
    )
}
