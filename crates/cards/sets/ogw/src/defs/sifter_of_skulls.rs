use crate::helpers::*;
use crate::ids::SIFTER_OF_SKULLS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Sifter of Skulls: Devoid (This card has no color.)
// Whenever another nontoken creature you control dies, create a 1/1 colorless Eldrazi Scion creature token. It has "Sacrifice this token: Add {C}." ({C} represents colorless mana.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(SIFTER_OF_SKULLS, "Sifter of Skulls", "{3}{B}", &["Eldrazi"], 4, 3)
        .devoid()
        .with_ability(
            Ability::triggered(
                Trigger::dies(creatures_you_control().other().token(false)),
                vec![],
                Effect::create_tokens(token("ogw", token_ids::ELDRAZI_SCION), 1),
            )
            .with_text("Whenever another nontoken creature you control dies, create a 1/1 colorless Eldrazi Scion creature token. It has \"Sacrifice this token: Add {C}.\" ({C} represents colorless mana.)"),
        )
}
