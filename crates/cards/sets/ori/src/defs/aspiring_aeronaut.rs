use crate::helpers::*;
use crate::ids::ASPIRING_AERONAUT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Aspiring Aeronaut: Flying (This creature can't be blocked except by creatures with flying or reach.)
// When this creature enters, create a 1/1 colorless Thopter artifact creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ASPIRING_AERONAUT,
        "Aspiring Aeronaut",
        "{3}{U}",
        &["Human", "Artificer"],
        1,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(Effect::create_tokens(token("ori", token_ids::THOPTER_1_1_COLORLESS), 1))
            .with_text("When this creature enters, create a 1/1 colorless Thopter artifact creature token with flying."),
    )
}
