use crate::helpers::*;
use crate::ids::GALACTIC_WAYFARER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Galactic Wayfarer: When this creature enters, create a Lander token. (It's an artifact with "{2}, {T}, Sacrifice this token: Search your library for a basic land card, put it onto the battlefield tapped, then shuffle.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GALACTIC_WAYFARER,
        "Galactic Wayfarer",
        "{2}{G}",
        &["Human", "Scout"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::create_tokens(token("eoe", token_ids::LANDER), 1),
        )
        .with_text("When this creature enters, create a Lander token."),
    )
}
