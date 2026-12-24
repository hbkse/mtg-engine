use crate::helpers::*;
use crate::ids::ELDRAZI_SKYSPAWNER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Eldrazi Skyspawner: Devoid (This card has no color.)
// Flying
// When this creature enters, create a 1/1 colorless Eldrazi Scion creature token. It has "Sacrifice this token: Add {C}."
pub fn card() -> CardDefinition {
    CardDefinition::creature(ELDRAZI_SKYSPAWNER, "Eldrazi Skyspawner", "{2}{U}", &["Eldrazi", "Drone"], 2, 1)
        .devoid()
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::create_tokens(token("bfz", token_ids::ELDRAZI_SCION), 1),
            )
            .with_text("When this creature enters, create a 1/1 colorless Eldrazi Scion creature token. It has \"Sacrifice this token: Add {C}.\""),
        )
}
