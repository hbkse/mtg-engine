use crate::helpers::*;
use crate::ids::VASTWOOD_SURGE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;

// Vastwood Surge: Kicker {4}
// Search your library for up to two basic land cards, put them onto the battlefield tapped, then shuffle. If this spell was kicked, put two +1/+1 counters on each creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(VASTWOOD_SURGE, "Vastwood Surge", "{3}{G}")
        .with_ability(Ability::kicker("{4}"))
        .spell(
            vec![],
            Effect::seq(vec![
                search_basic_lands(2, CardDestination::BattlefieldTapped),
                Effect::when(
                    Condition::Kicked,
                    Effect::PutCounters {
                        on: Objects::Matching(creatures_you_control()),
                        counter: CounterKind::PlusOnePlusOne,
                        count: mtg_engine_core::effect::Amount::Fixed(2),
                    },
                ),
            ]),
        )
}
