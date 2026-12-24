use crate::helpers::*;
use crate::ids::STALL_OUT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Stall Out: Tap target creature or Vehicle, then put three stun counters on it. (If a permanent with a stun counter would become untapped, remove one from it instead.)
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(STALL_OUT, "Stall Out", "{1}{U}")
        .spell(
            vec![TargetSpec::object(creature_or_vehicle())],
            Effect::seq(vec![
                Effect::Tap(Objects::Target(0)),
                Effect::PutCounters {
                    on: Objects::Target(0),
                    counter: stun(),
                    count: Amount::Fixed(3),
                },
            ]),
        )
        .with_ability(Ability::cycling("{2}"))
}
