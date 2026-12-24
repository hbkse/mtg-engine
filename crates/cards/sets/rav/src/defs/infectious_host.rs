use crate::helpers::*;
use crate::ids::INFECTIOUS_HOST;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::TargetSpec;

// Infectious Host: When this creature dies, target player loses 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INFECTIOUS_HOST,
        "Infectious Host",
        "{2}{B}",
        &["Zombie"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::player()],
            lose(2, PlayerRef::Target(0)),
        )
        .with_text("When this creature dies, target player loses 2 life."),
    )
}
