use crate::helpers::*;
use crate::ids::PARDIC_ARSONIST;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Pardic Arsonist: Threshold — As long as there are seven or more cards in your graveyard, this creature has "When this creature enters, it deals 3 damage to any target."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PARDIC_ARSONIST,
        "Pardic Arsonist",
        "{2}{R}{R}",
        &["Human", "Barbarian"],
        3,
        3,
    )
    .with_ability(threshold_has(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::any_target()],
            Effect::damage(3, 0),
        )
        .with_text("When this creature enters, it deals 3 damage to any target."),
    ))
}
