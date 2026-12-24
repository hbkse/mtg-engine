use crate::ids::RODEO_PYROMANCERS;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType::Red;
use mtg_engine_core::target::ObjectFilter;

// Rodeo Pyromancers: Whenever you cast your first spell each turn, add {R}{R}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RODEO_PYROMANCERS,
        "Rodeo Pyromancers",
        "{3}{R}",
        &["Human", "Mercenary"],
        3,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts_nth(Who::You, ObjectFilter::spell(), 1),
            vec![],
            Effect::produce(ManaProduce::Fixed(vec![Red, Red])),
        )
        .with_text("Whenever you cast your first spell each turn, add {R}{R}."),
    )
}
