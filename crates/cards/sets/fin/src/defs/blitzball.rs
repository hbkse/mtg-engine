use crate::helpers::*;
use crate::ids::BLITZBALL;
use mtg_engine_core::ability::{Ability, Cost, Who};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::ObjectFilter;

// Blitzball: {T}: Add one mana of any color.
// GOOOOAAAALLL! — {T}, Sacrifice this artifact: Draw two cards. Activate only if an opponent was dealt combat damage by a legendary creature this turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BLITZBALL, "Blitzball", "{3}")
        .with_ability(Ability::tap_for_mana_of_choice(&all_colors()))
        .with_ability(
            activated(
                vec![Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::draw(2),
                false,
                false,
                // Rule 602.5b: a timing restriction on activating, judged
                // when it's activated.
                Some(Condition::happened_this_turn(
                    EventFilter::new(EventKind::DamageDealt)
                        .source(ObjectFilter::creature().supertype(Supertype::Legendary))
                        .with(EventPredicate::Combat(true))
                        .with(EventPredicate::Player(Who::Opponent)),
                )),
            )
            .with_text("GOOOOAAAALLL! — {T}, Sacrifice this artifact: Draw two cards. Activate only if an opponent was dealt combat damage by a legendary creature this turn."),
        )
}
