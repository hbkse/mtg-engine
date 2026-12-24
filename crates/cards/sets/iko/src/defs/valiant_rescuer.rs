use crate::helpers::*;
use crate::ids::VALIANT_RESCUER;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Valiant Rescuer: Whenever you cycle another card for the first time each turn, create a 1/1 white Human Soldier creature token.
// Cycling {2}
pub fn card() -> CardDefinition {
    CardDefinition::creature(VALIANT_RESCUER, "Valiant Rescuer", "{1}{W}", &["Human", "Soldier"], 3, 1)
    .with_ability(Ability::triggered(
        match you_cycle() { Trigger::On(f) => Trigger::On(f.nth(1)), other => other },
        vec![],
        Effect::create_tokens(token("iko", token_ids::HUMAN_SOLDIER_1_1_WHITE), 1),
    )
    .with_text("Whenever you cycle another card for the first time each turn, create a 1/1 white Human Soldier creature token."))
    .with_ability(Ability::cycling("{2}"))
}
