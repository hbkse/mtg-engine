use crate::helpers::*;
use crate::ids::GODSIRE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Godsire: Vigilance
// {T}: Create an 8/8 Beast creature token that's red, green, and white.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GODSIRE, "Godsire", "{4}{R}{G}{G}{W}", &["Beast"], 8, 8)
        .with_keywords(&[Keyword::Vigilance])
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![],
                Effect::create_tokens(token("ala", token_ids::BEAST_8_8_WHITE_RED_GREEN), 1),
            )
            .with_text("{T}: Create an 8/8 Beast creature token that's red, green, and white."),
        )
}
