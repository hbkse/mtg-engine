use crate::helpers::*;
use crate::ids::CONSCRIPTED_INFANTRY;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Conscripted Infantry: When this creature dies, create a 1/1 colorless Soldier artifact creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CONSCRIPTED_INFANTRY,
        "Conscripted Infantry",
        "{2}{R}",
        &["Human", "Soldier"],
        3,
        1,
    )
    .with_ability(
        Ability::when_dies(Effect::create_tokens(
            token("bro", token_ids::SOLDIER_1_1_COLORLESS),
            1,
        ))
        .with_text(
            "When this creature dies, create a 1/1 colorless Soldier artifact creature token.",
        ),
    )
}
