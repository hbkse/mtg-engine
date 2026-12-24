use crate::helpers::*;
use crate::ids::INFESTATION_SAGE;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Infestation Sage: When this creature dies, create a 1/1 black and green Insect creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INFESTATION_SAGE,
        "Infestation Sage",
        "{B}",
        &["Elf", "Warlock"],
        1,
        1,
    )
    .with_ability(Ability::when_dies(Effect::create_tokens(
        token("fdn", token_ids::INSECT_1_1_BLACK_GREEN_FLYING),
        1,
    )).with_text("When this creature dies, create a 1/1 black and green Insect creature token with flying."))
}
