use crate::helpers::*;
use crate::ids::DEADLY_DERISION;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Deadly Derision: Destroy target creature or planeswalker. Create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::instant(DEADLY_DERISION, "Deadly Derision", "{2}{B}{B}").spell(
        vec![TargetSpec::object(creature_or_planeswalker())],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::create_tokens(token("mom", token_ids::TREASURE), 1),
        ]),
    )
}
