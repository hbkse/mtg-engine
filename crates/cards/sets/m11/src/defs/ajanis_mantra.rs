use crate::ids::AJANIS_MANTRA;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Ajani's Mantra: At the beginning of your upkeep, you may gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(AJANIS_MANTRA, "Ajani's Mantra", "{1}{W}").with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::gain_life(1)),
            },
        )
        .with_text("At the beginning of your upkeep, you may gain 1 life."),
    )
}
