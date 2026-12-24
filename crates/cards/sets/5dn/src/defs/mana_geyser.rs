use crate::helpers::*;
use crate::ids::MANA_GEYSER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::ManaProduce;
use mtg_engine_core::mana::ManaType;

// Mana Geyser: Add {R} for each tapped land your opponents control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MANA_GEYSER, "Mana Geyser", "{3}{R}{R}").spell(
        vec![],
        Effect::produce(ManaProduce::Per {
            mana: ManaType::Red,
            filter: land().tapped(true).opponent_controls(),
        }),
    )
}
