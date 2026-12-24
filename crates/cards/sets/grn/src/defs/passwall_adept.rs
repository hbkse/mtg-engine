use crate::helpers::*;
use crate::ids::PASSWALL_ADEPT;
use mtg_engine_core::ability::{Ability, Cost, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Passwall Adept: {2}{U}: Target creature can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PASSWALL_ADEPT,
        "Passwall Adept",
        "{1}{U}",
        &["Human", "Wizard"],
        1,
        3,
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
