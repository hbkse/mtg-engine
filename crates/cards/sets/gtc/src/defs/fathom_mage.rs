use crate::ids::FATHOM_MAGE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Fathom Mage: Evolve
// Whenever a +1/+1 counter is put on this creature, you may draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FATHOM_MAGE,
        "Fathom Mage",
        "{2}{G}{U}",
        &["Human", "Wizard"],
        1,
        1,
    )
    .with_ability(Ability::evolve())
    .with_ability(
        Ability::triggered(
            // Rule 603.2c: once for each counter put on it.
            Trigger::a_counter_put(
                ObjectFilter::attached_self(),
                CounterKind::PlusOnePlusOne,
                Who::Any,
            ),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::draw(1)),
            },
        )
        .with_text("Whenever a +1/+1 counter is put on this creature, you may draw a card."),
    )
}
