use crate::helpers::*;
use crate::ids::SPROUTING_THRINAX;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Sprouting Thrinax: When this creature dies, create three 1/1 green Saproling creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPROUTING_THRINAX,
        "Sprouting Thrinax",
        "{B}{R}{G}",
        &["Lizard"],
        3,
        3,
    )
    .with_ability(
        Ability::when_dies(Effect::create_tokens(token("ala", token_ids::SAPROLING), 3)).with_text(
            "When this creature dies, create three 1/1 green Saproling creature tokens.",
        ),
    )
}
