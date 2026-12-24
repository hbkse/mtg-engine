use crate::ids::SPRING_SPLASHER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Spring Splasher: Whenever this creature attacks, target creature defending player controls gets -3/-0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPRING_SPLASHER,
        "Spring Splasher",
        "{1}{U}",
        &["Frog", "Beast"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(
                ObjectFilter::creature().controlled_by(ControllerFilter::DefendingPlayer),
            )],
            Effect::pump(0, -3, 0),
        )
        .with_text("Whenever this creature attacks, target creature defending player controls gets -3/-0 until end of turn."),
    )
}
