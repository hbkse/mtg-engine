use crate::helpers::*;
use crate::ids::AGENTS_OF_HYDRA;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Agents of HYDRA: When this creature dies, create a 2/1 black Villain creature token with menace. (It can't be blocked except by two or more creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AGENTS_OF_HYDRA,
        "Agents of HYDRA",
        "{1}{B}",
        &["Human", "Spy", "Villain"],
        1,
        1,
    )
    .with_ability(
        Ability::when_dies(Effect::create_tokens(token("msh", token_ids::VILLAIN), 1)).with_text(
            "When this creature dies, create a 2/1 black Villain creature token with menace.",
        ),
    )
}
