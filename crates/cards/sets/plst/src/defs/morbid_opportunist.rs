use crate::ids::MORBID_OPPORTUNIST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;

// Morbid Opportunist: Whenever one or more other creatures die, draw a card. This ability triggers only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MORBID_OPPORTUNIST, "Morbid Opportunist", "{2}{B}", &["Human", "Rogue"], 1, 3)
        .with_ability(
            Ability::triggered_once_per_turn(
                Trigger::OneOrMore(EventFilter::dies(ObjectFilter::creature().other())),
                vec![],
                Effect::draw(1),
            )
            .with_text("Whenever one or more other creatures die, draw a card. This ability triggers only once each turn."),
        )
}
