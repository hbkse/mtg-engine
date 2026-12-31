use crate::helpers::*;
use crate::ids::LAID_TO_REST;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Laid to Rest: Whenever a Human you control dies, draw a card.
// Whenever a creature you control with a +1/+1 counter on it dies, you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(LAID_TO_REST, "Laid to Rest", "{3}{G}")
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::permanent().you_control().subtype("Human")),
                vec![],
                Effect::draw(1),
            )
            .with_text("Whenever a Human you control dies, draw a card."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::dies(creatures_you_control().with_counter(CounterKind::PlusOnePlusOne)),
                vec![],
                Effect::gain_life(2),
            )
            .with_text(
                "Whenever a creature you control with a +1/+1 counter on it dies, you gain 2 life.",
            ),
        )
}
