use crate::helpers::ice_age::may_pay;
use crate::ids::INHERITANCE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Inheritance: Whenever a creature dies, you may pay {3}. If you do, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(INHERITANCE, "Inheritance", "{W}").with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature()),
            vec![],
            may_pay("{3}", Effect::draw(1)),
        )
        .with_text("Whenever a creature dies, you may pay {3}. If you do, draw a card."),
    )
}
