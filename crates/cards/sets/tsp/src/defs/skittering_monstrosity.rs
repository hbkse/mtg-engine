use crate::ids::SKITTERING_MONSTROSITY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Skittering Monstrosity: When you cast a creature spell, sacrifice this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKITTERING_MONSTROSITY,
        "Skittering Monstrosity",
        "{3}{B}{B}",
        &["Horror"],
        5,
        5,
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(
                Who::You,
                ObjectFilter::spell().with_type(CardType::Creature),
            ),
            vec![],
            Effect::sacrifice(Objects::This),
        )
        .with_text("When you cast a creature spell, sacrifice this creature."),
    )
}
