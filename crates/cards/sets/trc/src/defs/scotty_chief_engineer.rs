use crate::helpers::*;
use crate::ids::SCOTTY_CHIEF_ENGINEER;
use mtg_engine_core::ability::{Ability, Cost, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Scotty, Chief Engineer: Tap an untapped artifact you control: Target creature can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCOTTY_CHIEF_ENGINEER,
        "Scotty, Chief Engineer",
        "{3}{U}",
        &["Human", "Artificer"],
        3,
        4,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![Cost::tap_matching(artifact().you_control(), 1)],
            vec![TargetSpec::creature()],
            Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
        )
        .with_text(
            "Tap an untapped artifact you control: Target creature can't be blocked this turn.",
        ),
    )
}
