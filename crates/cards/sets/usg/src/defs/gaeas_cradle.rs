use crate::helpers::*;
use crate::ids::GAEAS_CRADLE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;

// Gaea's Cradle: {T}: Add {G} for each creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::land(GAEAS_CRADLE, "Gaea's Cradle")
        .legendary()
        .with_ability(Ability::mana_ability(
            vec![Cost::Tap],
            Effect::produce(ManaProduce::Per {
                mana: ManaType::Green,
                filter: creatures_you_control(),
            }),
        ))
}
