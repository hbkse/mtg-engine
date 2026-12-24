use crate::helpers::token;
use crate::ids::GRIM_BOUNTY;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Grim Bounty: Destroy target creature or planeswalker. Create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GRIM_BOUNTY, "Grim Bounty", "{2}{B}{B}").spell(
        vec![TargetSpec::creature_or_planeswalker()],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::create_tokens(token("afr", token_ids::TREASURE), 1),
        ]),
    )
}
