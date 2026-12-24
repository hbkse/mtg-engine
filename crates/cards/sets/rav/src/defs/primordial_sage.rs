use crate::ids::PRIMORDIAL_SAGE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Primordial Sage: Whenever you cast a creature spell, you may draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PRIMORDIAL_SAGE,
        "Primordial Sage",
        "{4}{G}{G}",
        &["Spirit"],
        4,
        5,
    )
    .with_ability(
        Ability::triggered(
            mtg_engine_core::ability::Trigger::you_cast(
                ObjectFilter::spell().with_type(CardType::Creature),
            ),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::draw(1)),
            },
        )
        .with_text("Whenever you cast a creature spell, you may draw a card."),
    )
}
