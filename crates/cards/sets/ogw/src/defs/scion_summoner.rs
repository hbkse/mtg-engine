use crate::helpers::*;
use crate::ids::SCION_SUMMONER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Scion Summoner: Devoid (This card has no color.)
// When this creature enters, create a 1/1 colorless Eldrazi Scion creature token. It has "Sacrifice this token: Add {C}." ({C} represents colorless mana.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(SCION_SUMMONER, "Scion Summoner", "{2}{G}", &["Eldrazi", "Drone"], 2, 2)
        .devoid()
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::create_tokens(token("ogw", token_ids::ELDRAZI_SCION), 1),
            )
            .with_text("When this creature enters, create a 1/1 colorless Eldrazi Scion creature token. It has \"Sacrifice this token: Add {C}.\" ({C} represents colorless mana.)"),
        )
}
