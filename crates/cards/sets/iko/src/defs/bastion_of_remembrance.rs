use crate::helpers::*;
use crate::ids::BASTION_OF_REMEMBRANCE;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Bastion of Remembrance: When this enchantment enters, create a 1/1 white Human Soldier creature token.
// Whenever a creature you control dies, each opponent loses 1 life and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(BASTION_OF_REMEMBRANCE, "Bastion of Remembrance", "{2}{B}")
    .with_ability(Ability::when_enters(Effect::create_tokens(token("iko", token_ids::HUMAN_SOLDIER_1_1_WHITE), 1)).with_text("When this enchantment enters, create a 1/1 white Human Soldier creature token."))
    .with_ability(Ability::triggered(
        Trigger::dies(creatures_you_control()),
        vec![],
        drain(1),
    )
    .with_text("Whenever a creature you control dies, each opponent loses 1 life and you gain 1 life."))
}
