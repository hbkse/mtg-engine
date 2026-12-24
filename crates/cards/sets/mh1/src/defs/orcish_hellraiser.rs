use crate::helpers::*;
use crate::ids::ORCISH_HELLRAISER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Orcish Hellraiser: Echo {R} (At the beginning of your upkeep, if this came under your control since the beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
// When this creature dies, it deals 2 damage to target player or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ORCISH_HELLRAISER,
        "Orcish Hellraiser",
        "{1}{R}",
        &["Orc", "Warrior"],
        3,
        2,
    )
    .with_ability(Ability::echo("{R}"))
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::player_or_planeswalker()],
            Effect::damage(2, 0),
        )
        .with_text("When this creature dies, it deals 2 damage to target player or planeswalker."),
    )
}
