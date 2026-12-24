use crate::ids::GHITU_SLINGER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Ghitu Slinger: Echo {2}{R} (At the beginning of your upkeep, if this came under your control since the beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
// When this creature enters, it deals 2 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GHITU_SLINGER,
        "Ghitu Slinger",
        "{2}{R}",
        &["Human", "Nomad"],
        2,
        2,
    )
    .with_ability(Ability::echo("{2}{R}"))
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::any_target()],
            Effect::damage(2, 0),
        )
        .with_text("When this creature enters, it deals 2 damage to any target."),
    )
}
