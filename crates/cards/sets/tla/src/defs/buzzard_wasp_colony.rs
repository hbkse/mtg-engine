use crate::helpers::*;
use crate::ids::BUZZARD_WASP_COLONY;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Buzzard-Wasp Colony: Flying
// When this creature enters, you may sacrifice an artifact or creature. If you do, draw a card.
// Whenever another creature you control dies, if it had counters on it, put its counters on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BUZZARD_WASP_COLONY,
        "Buzzard-Wasp Colony",
        "{3}{B}",
        &["Bird", "Insect"],
        2,
        2,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::when_enters(Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Sacrifice {
                filter: artifact_or_creature().you_control(),
            },
            then: Some(Box::new(Effect::draw(1))),
            otherwise: None,
        })
        .with_text("When this creature enters, you may sacrifice an artifact or creature. If you do, draw a card."),
    )
    // Rule 603.4: an intervening "if"; the creature that died is judged as it
    // last existed on the battlefield.
    .with_ability(
        Ability::triggered_if(
            Trigger::dies(creatures_you_control().other()),
            Condition::Matches {
                what: Objects::Triggering,
                filter: ObjectFilter::in_zone(FilterZone::Any).with_any_counter(),
            },
            vec![],
            Effect::PutItsCounters {
                from: Objects::Triggering,
                on: Objects::This,
            },
        )
        .with_text("Whenever another creature you control dies, if it had counters on it, put its counters on this creature."),
    )
}
