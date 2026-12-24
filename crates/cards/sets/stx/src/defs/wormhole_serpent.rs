use crate::helpers::*;
use crate::ids::WORMHOLE_SERPENT;
use mtg_engine_core::ability::{Ability, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Wormhole Serpent: {3}{U}: Target creature can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WORMHOLE_SERPENT,
        "Wormhole Serpent",
        "{4}{U}",
        &["Serpent"],
        3,
        5,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}{U}")],
            vec![TargetSpec::creature()],
            Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
        )
        .with_text("{3}{U}: Target creature can't be blocked this turn."),
    )
}
