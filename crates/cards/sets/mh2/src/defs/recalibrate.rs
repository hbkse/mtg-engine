use crate::ids::RECALIBRATE;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::TargetSpec;

// Recalibrate: Return target creature to its owner's hand. If you've discarded a card this turn, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RECALIBRATE, "Recalibrate", "{1}{U}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Target(0)),
            Effect::when(
                Condition::happened_this_turn(EventFilter::discarded(Who::You)),
                Effect::draw(1),
            ),
        ]),
    )
}
