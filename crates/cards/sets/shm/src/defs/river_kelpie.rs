use crate::ids::RIVER_KELPIE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// River Kelpie: Whenever this creature or another permanent enters from a graveyard, draw a card.
// Whenever a player casts a spell from a graveyard, draw a card.
// Persist (When this creature dies, if it had no -1/-1 counters on it, return it to the battlefield under its owner's control with a -1/-1 counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(RIVER_KELPIE, "River Kelpie", "{3}{U}{U}", &["Beast"], 3, 3)
        .with_ability(
            Ability::triggered(
                // Rule 603.6a: "enters from a graveyard".
                Trigger::On(
                    EventFilter::enters(ObjectFilter::permanent()).from(FilterZone::Graveyard),
                ),
                vec![],
                Effect::draw(1),
            )
            .with_text(
                "Whenever this creature or another permanent enters from a graveyard, draw a card.",
            ),
        )
        .with_ability(
            Ability::triggered(
                Trigger::casts(
                    Who::Any,
                    ObjectFilter::spell().cast_from(FilterZone::Graveyard),
                ),
                vec![],
                Effect::draw(1),
            )
            .with_text("Whenever a player casts a spell from a graveyard, draw a card."),
        )
        .with_ability(Ability::persist())
}
