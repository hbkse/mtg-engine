use crate::ids::FOOTLIGHT_FIEND;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Footlight Fiend: When this creature dies, it deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FOOTLIGHT_FIEND,
        "Footlight Fiend",
        "{B/R}",
        &["Devil"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::attached_self()),
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        )
        .with_text("When this creature dies, it deals 1 damage to any target."),
    )
}
