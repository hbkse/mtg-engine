use crate::helpers::*;
use crate::ids::BROOD_MONITOR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Brood Monitor: Devoid (This card has no color.)
// When this creature enters, create three 1/1 colorless Eldrazi Scion creature tokens. They have "Sacrifice this token: Add {C}."
pub fn card() -> CardDefinition {
    CardDefinition::creature(BROOD_MONITOR, "Brood Monitor", "{4}{G}{G}", &["Eldrazi", "Drone"], 3, 3)
        .devoid()
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::create_tokens(token("bfz", token_ids::ELDRAZI_SCION), 3),
            )
            .with_text("When this creature enters, create three 1/1 colorless Eldrazi Scion creature tokens. They have \"Sacrifice this token: Add {C}.\""),
        )
}
