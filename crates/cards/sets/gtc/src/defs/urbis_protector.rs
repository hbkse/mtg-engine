use crate::helpers::*;
use crate::ids::URBIS_PROTECTOR;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Urbis Protector: When this creature enters, create a 4/4 white Angel creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        URBIS_PROTECTOR,
        "Urbis Protector",
        "{4}{W}{W}",
        &["Human", "Cleric"],
        1,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("gtc", token_ids::ANGEL_4_4_WHITE_FLYING),
            1,
        ))
        .with_text(
            "When this creature enters, create a 4/4 white Angel creature token with flying.",
        ),
    )
}
