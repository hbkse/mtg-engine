use crate::ids::AVALANCHE_TUSKER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Avalanche Tusker: Whenever this creature attacks, target creature defending player controls blocks it this combat if able.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AVALANCHE_TUSKER,
        "Avalanche Tusker",
        "{2}{G}{U}{R}",
        &["Elephant", "Warrior"],
        6,
        4,
    )
    .with_ability(
        Ability::triggered(
            mtg_engine_core::ability::Trigger::this_attacks(),
            vec![TargetSpec::object(
                ObjectFilter::creature().controlled_by(ControllerFilter::DefendingPlayer),
            )],
            Effect::must_block(Objects::Target(0), Objects::This),
        )
        .with_text("Whenever this creature attacks, target creature defending player controls blocks it this combat if able."),
    )
}
