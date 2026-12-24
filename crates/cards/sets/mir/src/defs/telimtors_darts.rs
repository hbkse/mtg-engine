use crate::helpers::*;
use crate::ids::TELIMTORS_DARTS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Telim'Tor's Darts: {2}, {T}: This artifact deals 1 damage to target player or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(TELIMTORS_DARTS, "Telim'Tor's Darts", "{2}").with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::Tap],
            vec![TargetSpec::player_or_planeswalker()],
            Effect::damage(1, 0),
        )
        .with_text("{2}, {T}: This artifact deals 1 damage to target player or planeswalker."),
    )
}
