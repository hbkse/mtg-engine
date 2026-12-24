use crate::helpers::*;
use crate::ids::RITHS_ATTENDANT;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType::*;

// Rith's Attendant: {1}, Sacrifice this creature: Add {R}{G}{W}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RITHS_ATTENDANT, "Rith's Attendant", "{5}", &["Golem"], 3, 3)
        .also_type(CardType::Artifact)
        .with_ability(mana_ability(
            vec![mana("{1}"), Cost::SacrificeThis],
            Effect::produce(ManaProduce::Fixed(vec![Red, Green, White])),
        ))
}
