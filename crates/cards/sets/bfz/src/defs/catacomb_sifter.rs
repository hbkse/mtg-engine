use crate::helpers::*;
use crate::ids::CATACOMB_SIFTER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Catacomb Sifter: Devoid (This card has no color.)
// When this creature enters, create a 1/1 colorless Eldrazi Scion creature token. It has "Sacrifice this token: Add {C}."
// Whenever another creature you control dies, scry 1. (Look at the top card of your library. You may put that card on the bottom.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(CATACOMB_SIFTER, "Catacomb Sifter", "{1}{B}{G}", &["Eldrazi", "Drone"], 2, 3)
        .devoid()
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::create_tokens(token("bfz", token_ids::ELDRAZI_SCION), 1),
            )
            .with_text("When this creature enters, create a 1/1 colorless Eldrazi Scion creature token. It has \"Sacrifice this token: Add {C}.\""),
        )
        .with_ability(
            Ability::triggered(
                Trigger::dies(creatures_you_control().other()),
                vec![],
                Effect::scry(1),
            )
            .with_text("Whenever another creature you control dies, scry 1. (Look at the top card of your library. You may put that card on the bottom.)"),
        )
}
