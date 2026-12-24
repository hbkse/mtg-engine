use crate::helpers::*;
use crate::ids::STALL_FOR_TIME;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Stall for Time: Kicker {1}{U} (You may pay an additional {1}{U} as you cast this spell.)
// Tap up to two target creatures. If this spell was kicked, put a stun counter on each of those creatures. (If a permanent with a stun counter would become untapped, remove one from it instead.)
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(STALL_FOR_TIME, "Stall for Time", "{2}{W}")
        .with_ability(Ability::kicker("{1}{U}"))
        .spell(
            vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
            Effect::seq(vec![
                Effect::Tap(Objects::EachTarget),
                Effect::when(
                    Condition::Kicked,
                    Effect::PutCounters {
                        on: Objects::EachTarget,
                        counter: stun(),
                        count: Amount::Fixed(1),
                    },
                ),
                Effect::draw(1),
            ]),
        )
}
