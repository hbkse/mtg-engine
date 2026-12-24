use crate::helpers::*;
use crate::ids::ARADESH_THE_FOUNDER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::{EventRole, FilterZone, ObjectFilter};

// Aradesh, the Founder: Enlist (As this creature attacks, you may tap a nonattacking creature you control without summoning sickness. When you do, add its power to this creature's until end of turn.)
// Whenever a creature you control attacks, if it enlisted a creature this combat, the creature that attacked gains double strike until end of turn. If that creature's power is 4 or greater, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ARADESH_THE_FOUNDER, "Aradesh, the Founder", "{2}{W}", &["Human", "Soldier"], 1, 4)
        .legendary()
        .with_ability(Ability::enlist())
        .with_ability(
            Ability::triggered_if(
                Trigger::attacks(creatures_you_control()),
                // Rule 603.4: whether that attacker enlisted (702.154c), whatever
                // became of the enlisted creature.
                Condition::Matches {
                    what: Objects::Triggering,
                    filter: ObjectFilter::in_zone(FilterZone::Any).events_during(
                        EventFilter::new(EventKind::Enlisted),
                        EventRole::Object,
                        Window::ThisCombat,
                    ),
                },
                vec![],
                Effect::seq(vec![
                    Effect::gain_keyword(Objects::Triggering, Keyword::DoubleStrike),
                    // Its power now, or as it last existed (608.2h).
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: Amount::Quantity { of: Objects::Triggering, what: Quantity::Power },
                            n: 4,
                        },
                        Effect::draw(1),
                    ),
                ]),
            )
            .with_text("Whenever a creature you control attacks, if it enlisted a creature this combat, the creature that attacked gains double strike until end of turn. If that creature's power is 4 or greater, draw a card."),
        )
}
