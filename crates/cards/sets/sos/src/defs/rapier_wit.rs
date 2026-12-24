use crate::ids::RAPIER_WIT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Rapier Wit: Tap target creature. If it's your turn, put a stun counter on it. (If a permanent with a stun counter would become untapped, remove one from it instead.)
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RAPIER_WIT, "Rapier Wit", "{1}{W}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::Tap(Objects::Target(0)),
            Effect::when(
                Condition::YourTurn,
                Effect::PutCounters {
                    on: Objects::Target(0),
                    counter: CounterKind::Named("stun".to_string()),
                    count: Amount::Fixed(1),
                },
            ),
            Effect::draw(1),
        ]),
    )
}
