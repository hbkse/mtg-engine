use crate::helpers::*;
use crate::ids::REKINDLING_PHOENIX;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Rekindling Phoenix: Flying
// When this creature dies, create a 0/1 red Elemental creature token with "At the beginning of your upkeep, sacrifice this token and return target card named Rekindling Phoenix from your graveyard to the battlefield. It gains haste until end of turn."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        REKINDLING_PHOENIX,
        "Rekindling Phoenix",
        "{2}{R}{R}",
        &["Phoenix"],
        4,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::when_dies(Effect::create_tokens(
            token("rix", token_ids::ELEMENTAL_0_1_RED),
            1,
        ))
        .with_text("When this creature dies, create a 0/1 red Elemental creature token with \"At the beginning of your upkeep, sacrifice this token and return target card named Rekindling Phoenix from your graveyard to the battlefield. It gains haste until end of turn.\""),
    )
}
