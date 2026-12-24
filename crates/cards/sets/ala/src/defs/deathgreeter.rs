use crate::ids::DEATHGREETER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Deathgreeter: Whenever another creature dies, you may gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEATHGREETER,
        "Deathgreeter",
        "{B}",
        &["Human", "Shaman"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature().other()),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::gain_life(1)),
            },
        )
        .with_text("Whenever another creature dies, you may gain 1 life."),
    )
}
