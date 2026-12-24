use crate::ids::FLAMETONGUE_KAVU;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Flametongue Kavu: When this creature enters, it deals 4 damage to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLAMETONGUE_KAVU,
        "Flametongue Kavu",
        "{3}{R}",
        &["Kavu"],
        4,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            Effect::damage(4, 0),
        )
        .with_text("When this creature enters, it deals 4 damage to target creature."),
    )
}
