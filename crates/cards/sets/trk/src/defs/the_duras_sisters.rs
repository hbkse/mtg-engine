use crate::helpers::*;
use crate::ids::THE_DURAS_SISTERS;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// The Duras Sisters: When The Duras Sisters die, create a 2/1 red Klingon Warrior creature token with haste.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THE_DURAS_SISTERS,
        "The Duras Sisters",
        "{B/R}{B/R}",
        &["Klingon", "Warrior"],
        3,
        2,
    )
    .legendary()
    .with_ability(
        Ability::when_dies(Effect::create_tokens(
            token("trk", token_ids::KLINGON_WARRIOR),
            1,
        ))
        .with_text("When The Duras Sisters die, create a 2/1 red Klingon Warrior creature token with haste."),
    )
}
