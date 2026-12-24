use crate::helpers::*;
use crate::ids::SKAAB_WRANGLER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Skaab Wrangler: Tap three untapped creatures you control: Tap target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKAAB_WRANGLER,
        "Skaab Wrangler",
        "{1}{U}",
        &["Human", "Wizard"],
        2,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::tap_matching(creatures_you_control().tapped(false), 3)],
            vec![TargetSpec::creature()],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("Tap three untapped creatures you control: Tap target creature."),
    )
}
