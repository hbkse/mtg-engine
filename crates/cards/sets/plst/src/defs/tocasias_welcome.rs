use crate::ids::TOCASIAS_WELCOME;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Tocasia's Welcome: Whenever one or more creatures you control with mana value 3 or less enter, draw a card. This ability triggers only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(TOCASIAS_WELCOME, "Tocasia's Welcome", "{2}{W}").with_ability(
        Ability::triggered_once_per_turn(
            Trigger::OneOrMore(EventFilter::enters(
                ObjectFilter::creature().you_control().max_mana_value(3),
            )),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever one or more creatures you control with mana value 3 or less enter, draw a card. This ability triggers only once each turn."),
    )
}
