use crate::helpers::*;
use crate::ids::PATRON_OF_THE_ARTS;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Patron of the Arts: When this creature enters or dies, create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PATRON_OF_THE_ARTS,
        "Patron of the Arts",
        "{2}{R}",
        &["Dragon", "Noble"],
        3,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_dies()]),
            vec![],
            Effect::create_tokens(token("clb", token_ids::TREASURE), 1),
        )
        .with_text("When this creature enters or dies, create a Treasure token."),
    )
}
