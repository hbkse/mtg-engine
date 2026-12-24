use crate::helpers::*;
use crate::ids::TALRAND_SKY_SUMMONER;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Talrand, Sky Summoner: Whenever you cast an instant or sorcery spell, create a 2/2 blue Drake creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TALRAND_SKY_SUMMONER,
        "Talrand, Sky Summoner",
        "{2}{U}{U}",
        &["Merfolk", "Wizard"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            you_cast_instant_or_sorcery(),
            vec![],
            Effect::create_tokens(token("m13", token_ids::DRAKE_2_2_BLUE), 1),
        )
        .with_text("Whenever you cast an instant or sorcery spell, create a 2/2 blue Drake creature token with flying."),
    )
}
