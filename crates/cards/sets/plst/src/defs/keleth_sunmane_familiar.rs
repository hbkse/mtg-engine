use crate::helpers::*;
use crate::ids::KELETH_SUNMANE_FAMILIAR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Keleth, Sunmane Familiar: Whenever a commander you control attacks, put a +1/+1 counter on it.
// Partner (You can have two commanders if both have partner.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KELETH_SUNMANE_FAMILIAR,
        "Keleth, Sunmane Familiar",
        "{1}{W}",
        &["Horse"],
        1,
        1,
    )
    .legendary()
    .with_keywords(&[mtg_engine_core::ability::Keyword::Partner])
    .with_ability(
        Ability::triggered(
            Trigger::attacks(creatures_you_control().commander()),
            vec![],
            plus_one_counter(Objects::Triggering),
        )
        .with_text("Whenever a commander you control attacks, put a +1/+1 counter on it."),
    )
}
