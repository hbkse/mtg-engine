use crate::helpers::*;
use crate::ids::CORALHELM_GUIDE;
use mtg_engine_core::ability::{Ability, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Coralhelm Guide: {4}{U}: Target creature can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CORALHELM_GUIDE,
        "Coralhelm Guide",
        "{1}{U}",
        &["Merfolk", "Scout", "Ally"],
        2,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{4}{U}")],
            vec![TargetSpec::creature()],
            Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
        )
        .with_text("{4}{U}: Target creature can't be blocked this turn."),
    )
}
