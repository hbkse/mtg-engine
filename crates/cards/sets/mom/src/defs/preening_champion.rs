use crate::helpers::*;
use crate::ids::PREENING_CHAMPION;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Preening Champion: Flying
// When this creature enters, create a 1/1 blue and red Elemental creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PREENING_CHAMPION,
        "Preening Champion",
        "{2}{U}",
        &["Bird", "Knight"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("mom", token_ids::ELEMENTAL_1_1_BLUE_RED),
            1,
        ))
        .with_text(
            "When this creature enters, create a 1/1 blue and red Elemental creature token.",
        ),
    )
}
