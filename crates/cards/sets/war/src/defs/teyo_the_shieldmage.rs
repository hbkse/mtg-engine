use crate::helpers::*;
use crate::ids::TEYO_THE_SHIELDMAGE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Teyo, the Shieldmage: You have hexproof.
// −2: Create a 0/3 white Wall creature token with defender.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        TEYO_THE_SHIELDMAGE,
        "Teyo, the Shieldmage",
        "{2}{W}",
        "Teyo",
        5,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::you_have(Ability::Keyword(
        Keyword::Hexproof,
    ))))
    .with_ability(
        Ability::loyalty(
            -2,
            vec![],
            Effect::create_tokens(token("war", token_ids::WALL_0_3_WHITE), 1),
        )
        .with_text("−2: Create a 0/3 white Wall creature token with defender."),
    )
}
