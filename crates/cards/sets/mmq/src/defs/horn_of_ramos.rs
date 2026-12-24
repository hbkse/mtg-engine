use crate::helpers::*;
use crate::ids::HORN_OF_RAMOS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;

// Horn of Ramos: {T}: Add {G}.
// Sacrifice this artifact: Add {G}.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(HORN_OF_RAMOS, "Horn of Ramos", "{3}")
        .with_ability(Ability::tap_for_mana(ManaType::Green))
        .with_ability(mana_ability(
            vec![Cost::SacrificeThis],
            Effect::produce(ManaProduce::Fixed(vec![ManaType::Green])),
        ))
}
