use crate::helpers::*;
use crate::ids::GHIRAPUR_GEARCRAFTER;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Ghirapur Gearcrafter: When this creature enters, create a 1/1 colorless Thopter artifact creature token with flying. (A creature with flying can't be blocked except by creatures with flying or reach.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GHIRAPUR_GEARCRAFTER,
        "Ghirapur Gearcrafter",
        "{2}{R}",
        &["Human", "Artificer"],
        2,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(token("ori", token_ids::THOPTER_1_1_COLORLESS), 1))
            .with_text("When this creature enters, create a 1/1 colorless Thopter artifact creature token with flying."),
    )
}
