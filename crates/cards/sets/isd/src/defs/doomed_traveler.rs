use crate::helpers::*;
use crate::ids::DOOMED_TRAVELER;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Doomed Traveler: When this creature dies, create a 1/1 white Spirit creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DOOMED_TRAVELER,
        "Doomed Traveler",
        "{W}",
        &["Human", "Soldier"],
        1,
        1,
    )
    .with_ability(
        Ability::when_dies(Effect::create_tokens(
            token("isd", token_ids::SPIRIT_1_1_WHITE_FLYING),
            1,
        ))
        .with_text(
            "When this creature dies, create a 1/1 white Spirit creature token with flying.",
        ),
    )
}
