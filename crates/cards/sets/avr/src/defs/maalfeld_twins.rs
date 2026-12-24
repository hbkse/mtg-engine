use crate::helpers::*;
use crate::ids::MAALFELD_TWINS;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Maalfeld Twins: When this creature dies, create two 2/2 black Zombie creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAALFELD_TWINS,
        "Maalfeld Twins",
        "{5}{B}",
        &["Zombie"],
        4,
        4,
    )
    .with_ability(
        Ability::when_dies(Effect::create_tokens(
            token("fdn", token_ids::ZOMBIE_2_2_BLACK),
            2,
        ))
        .with_text("When this creature dies, create two 2/2 black Zombie creature tokens."),
    )
}
