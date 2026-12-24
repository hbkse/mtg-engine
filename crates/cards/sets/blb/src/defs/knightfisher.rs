use crate::helpers::*;
use crate::ids::KNIGHTFISHER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Knightfisher: Flying
// Whenever another nontoken Bird you control enters, create a 1/1 blue Fish creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KNIGHTFISHER,
        "Knightfisher",
        "{3}{U}{U}",
        &["Bird", "Knight"],
        4,
        5,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .subtype("Bird")
                    .token(false)
                    .you_control()
                    .other(),
            ),
            vec![],
            Effect::create_tokens(token("blb", token_ids::FISH_1_1_BLUE), 1),
        )
        .with_text("Whenever another nontoken Bird you control enters, create a 1/1 blue Fish creature token."),
    )
}
