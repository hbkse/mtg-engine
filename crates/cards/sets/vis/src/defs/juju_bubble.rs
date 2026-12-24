use crate::helpers::*;
use crate::ids::JUJU_BUBBLE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::ObjectFilter;

// Juju Bubble: Cumulative upkeep {1} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
// When you play a card, sacrifice this artifact.
// {2}: You gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(JUJU_BUBBLE, "Juju Bubble", "{1}")
        .with_ability(Ability::cumulative_upkeep("{1}"))
        .with_ability(
            Ability::triggered(
                // Rule 108.2: a cast copy of a card isn't a card.
                Trigger::AnyOf(vec![
                    Trigger::casts(Who::You, ObjectFilter::spell().represented_by_card()),
                    Trigger::On(EventFilter::new(EventKind::LandPlayed).by(Who::You)),
                ]),
                vec![],
                Effect::sacrifice(Objects::Matching(ObjectFilter::attached_self())),
            )
            .with_text("When you play a card, sacrifice this artifact."),
        )
        .with_ability(
            Ability::activated(vec![mana("{2}")], vec![], Effect::gain_life(1))
                .with_text("{2}: You gain 1 life."),
        )
}
