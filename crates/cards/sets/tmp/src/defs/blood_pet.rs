use crate::helpers::*;
use crate::ids::BLOOD_PET;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType;

// Blood Pet: Sacrifice this creature: Add {B}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BLOOD_PET, "Blood Pet", "{B}", &["Thrull"], 1, 1).with_ability(
        mana_ability(vec![Cost::SacrificeThis], Effect::add_mana(ManaType::Black)),
    )
}
