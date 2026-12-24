use crate::helpers::*;
use crate::ids::SCORCHED_RUSALKA;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Scorched Rusalka: {R}, Sacrifice a creature: This creature deals 1 damage to target player or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCORCHED_RUSALKA,
        "Scorched Rusalka",
        "{R}",
        &["Spirit"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{R}"), Cost::SacrificeMatching(creatures_you_control())],
            vec![TargetSpec::player_or_planeswalker()],
            Effect::damage(1, 0),
        )
        .with_text("{R}, Sacrifice a creature: This creature deals 1 damage to target player or planeswalker."),
    )
}
