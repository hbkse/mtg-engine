use crate::helpers::*;
use crate::ids::UNDERCITY_SCROUNGER;
use crate::token_ids;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect};

// Undercity Scrounger: {T}: Create a Treasure token. Activate only if a creature died this turn. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UNDERCITY_SCROUNGER,
        "Undercity Scrounger",
        "{2}{B}",
        &["Human", "Rogue"],
        1,
        4,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        activated(
            vec![Cost::Tap],
            vec![],
            Effect::create_tokens(token("neo", token_ids::TREASURE), 1),
            false,
            false,
            Some(Condition::creature_died_this_turn()),
        )
        .with_text("{T}: Create a Treasure token. Activate only if a creature died this turn."),
    )
}
