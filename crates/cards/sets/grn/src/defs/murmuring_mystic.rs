use crate::helpers::*;
use crate::ids::MURMURING_MYSTIC;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Murmuring Mystic: Whenever you cast an instant or sorcery spell, create a 1/1 blue Bird Illusion creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MURMURING_MYSTIC,
        "Murmuring Mystic",
        "{3}{U}",
        &["Human", "Wizard"],
        1,
        5,
    )
    .with_ability(
        Ability::triggered(
            you_cast_instant_or_sorcery(),
            vec![],
            Effect::create_tokens(token("grn", token_ids::BIRD_ILLUSION), 1),
        )
        .with_text("Whenever you cast an instant or sorcery spell, create a 1/1 blue Bird Illusion creature token with flying."),
    )
}
