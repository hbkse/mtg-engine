use crate::helpers::*;
use crate::ids::DOOMED_DISSENTER;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Doomed Dissenter: When this creature dies, create a 2/2 black Zombie creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DOOMED_DISSENTER,
        "Doomed Dissenter",
        "{1}{B}",
        &["Human"],
        1,
        1,
    )
    .with_ability(
        Ability::when_dies(Effect::create_tokens(
            token("m19", token_ids::ZOMBIE_2_2_BLACK),
            1,
        ))
        .with_text("When this creature dies, create a 2/2 black Zombie creature token."),
    )
}
