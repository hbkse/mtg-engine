use crate::helpers::*;
use crate::ids::INCUBATOR_DRONE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Incubator Drone: Devoid (This card has no color.)
// When this creature enters, create a 1/1 colorless Eldrazi Scion creature token. It has "Sacrifice this token: Add {C}."
pub fn card() -> CardDefinition {
    CardDefinition::creature(INCUBATOR_DRONE, "Incubator Drone", "{3}{U}", &["Eldrazi", "Drone"], 2, 3)
        .devoid()
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::create_tokens(token("bfz", token_ids::ELDRAZI_SCION), 1),
            )
            .with_text("When this creature enters, create a 1/1 colorless Eldrazi Scion creature token. It has \"Sacrifice this token: Add {C}.\""),
        )
}
