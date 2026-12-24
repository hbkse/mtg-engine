use crate::ids::FAVOR_OF_THE_WOODS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Favor of the Woods: Enchant creature
// Whenever enchanted creature blocks, you gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        FAVOR_OF_THE_WOODS,
        "Favor of the Woods",
        "{2}{G}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::triggered(
            Trigger::Blocks {
                what: ObjectFilter::attached(),
                each_creature: false,
                blocked: None,
            },
            vec![],
            Effect::gain_life(3),
        )
        .with_text("Whenever enchanted creature blocks, you gain 3 life."),
    )
}
