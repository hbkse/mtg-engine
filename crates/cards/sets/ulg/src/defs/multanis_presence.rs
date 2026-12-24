use crate::ids::MULTANIS_PRESENCE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Multani's Presence: Whenever a spell you've cast is countered, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MULTANIS_PRESENCE, "Multani's Presence", "{G}")
        // Rule 707.10: a copy of a spell isn't cast.
        .with_ability(
            Ability::triggered(
                Trigger::On(
                    EventFilter::new(EventKind::SpellCountered)
                        .object(ObjectFilter::spell().cast_by(ControllerFilter::You)),
                ),
                vec![],
                Effect::draw(1),
            )
            .with_text("Whenever a spell you've cast is countered, draw a card."),
        )
}
