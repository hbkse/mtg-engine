use crate::ids::SKITTERING_SKIRGE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Skittering Skirge: Flying
// When you cast a creature spell, sacrifice this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKITTERING_SKIRGE,
        "Skittering Skirge",
        "{B}{B}",
        &["Phyrexian", "Imp"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Flying])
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
