use crate::helpers::*;
use crate::ids::SCALESTORM_SUMMONER;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Scalestorm Summoner: Whenever this creature attacks, create a 3/1 red Dinosaur creature token if you control a creature with power 4 or greater.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCALESTORM_SUMMONER,
        "Scalestorm Summoner",
        "{2}{R}",
        &["Human", "Warlock"],
        3,
        3,
    )
    .with_ability(
        Ability::when_attacks(Effect::when(
            ferocious(),
            Effect::create_tokens(token("otj", token_ids::DINOSAUR_3_1_RED), 1),
        ))
        .with_text("Whenever this creature attacks, create a 3/1 red Dinosaur creature token if you control a creature with power 4 or greater."),
    )
}
