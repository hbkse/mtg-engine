use crate::ids::BLOOD_VASSAL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;

// Blood Vassal: Sacrifice this creature: Add {B}{B}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BLOOD_VASSAL, "Blood Vassal", "{2}{B}", &["Thrull"], 2, 2)
        .with_ability(Ability::mana_ability(
            vec![Cost::SacrificeThis],
            Effect::produce(ManaProduce::Fixed(vec![ManaType::Black, ManaType::Black])),
        ))
}
