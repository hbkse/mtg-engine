use crate::ids::SKITTERING_HORROR;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Skittering Horror: When you cast a creature spell, sacrifice this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKITTERING_HORROR,
        "Skittering Horror",
        "{2}{B}",
        &["Phyrexian", "Horror"],
        4,
        3,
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
