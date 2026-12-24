use crate::helpers::*;
use crate::ids::EXHIBITION_MAGICIAN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Exhibition Magician: When this creature enters, choose one —
// • Create a 1/1 green and white Citizen creature token.
// • Create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EXHIBITION_MAGICIAN,
        "Exhibition Magician",
        "{2}{R}",
        &["Human", "Wizard"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered_modal(
            Trigger::this_enters(),
            None,
            vec![
                (
                    vec![],
                    Effect::create_tokens(token("snc", token_ids::CITIZEN_1_1_WHITE_GREEN), 1),
                ),
                (
                    vec![],
                    Effect::create_tokens(token("snc", token_ids::TREASURE), 1),
                ),
            ],
            false,
        )
        .with_text("When this creature enters, choose one —\n• Create a 1/1 green and white Citizen creature token.\n• Create a Treasure token."),
    )
}
