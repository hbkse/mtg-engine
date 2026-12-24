use crate::helpers::*;
use crate::ids::SPLASH_LASHER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Splash Lasher: Offspring {1}{U} (You may pay an additional {1}{U} as you cast this spell. If you do, when this creature enters, create a 1/1 token copy of it.)
// When this creature enters, tap up to one target creature and put a stun counter on it. (If a permanent with a stun counter would become untapped, remove one from it instead.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPLASH_LASHER,
        "Splash Lasher",
        "{3}{U}",
        &["Frog", "Wizard"],
        3,
        3,
    )
    .offspring("{1}{U}")
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().optional()],
            tap_and_stun(Objects::Target(0)),
        )
        .with_text("When this creature enters, tap up to one target creature and put a stun counter on it."),
    )
}
