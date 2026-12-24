use crate::helpers::*;
use crate::ids::FOUNDRY_STREET_DENIZEN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;

// Foundry Street Denizen: Whenever another red creature you control enters, this creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FOUNDRY_STREET_DENIZEN,
        "Foundry Street Denizen",
        "{R}",
        &["Goblin", "Warrior"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(creatures_you_control().color(Color::Red).other()),
            vec![],
            Effect::pump_self(1, 0),
        )
        .with_text("Whenever another red creature you control enters, this creature gets +1/+0 until end of turn."),
    )
}
