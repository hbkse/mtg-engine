use crate::helpers::*;
use crate::ids::ELVENKINGS_HARPER;
use mtg_engine_core::ability::{Ability, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Elvenking's Harper: {4}{U}: Target creature can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELVENKINGS_HARPER,
        "Elvenking's Harper",
        "{1}{U}",
        &["Elf", "Bard"],
        2,
        2,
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
