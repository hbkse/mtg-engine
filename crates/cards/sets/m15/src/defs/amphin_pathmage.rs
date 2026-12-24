use crate::helpers::*;
use crate::ids::AMPHIN_PATHMAGE;
use mtg_engine_core::ability::{Ability, Cost, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Amphin Pathmage: {2}{U}: Target creature can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AMPHIN_PATHMAGE,
        "Amphin Pathmage",
        "{3}{U}",
        &["Salamander", "Wizard"],
        3,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Mana(cost("{2}{U}"))],
            vec![TargetSpec::creature()],
            Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
        )
        .with_text("{2}{U}: Target creature can't be blocked this turn."),
    )
}
