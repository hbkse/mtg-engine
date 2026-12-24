use crate::ids::NYX_FLEECE_RAM;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;

// Nyx-Fleece Ram: At the beginning of your upkeep, you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(NYX_FLEECE_RAM, "Nyx-Fleece Ram", "{1}{W}", &["Sheep"], 0, 5)
        .also_type(CardType::Enchantment)
        .with_ability(
            Ability::triggered(Trigger::your_upkeep(), vec![], Effect::gain_life(1))
                .with_text("At the beginning of your upkeep, you gain 1 life."),
        )
}
