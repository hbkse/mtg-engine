use crate::helpers::*;
use crate::ids::FEAR_OF_IMMOBILITY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Fear of Immobility: When this creature enters, tap up to one target creature. If an opponent controls that creature, put a stun counter on it. (If a permanent with a stun counter would become untapped, remove one from it instead.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FEAR_OF_IMMOBILITY,
        "Fear of Immobility",
        "{4}{W}",
        &["Nightmare"],
        4,
        4,
    )
    .also_type(CardType::Enchantment)
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().optional()],
            Effect::seq(vec![
                Effect::Tap(Objects::Target(0)),
                Effect::when(
                    Condition::Matches {
                        what: Objects::Target(0),
                        filter: ObjectFilter::creature().opponent_controls(),
                    },
                    Effect::PutCounters {
                        on: Objects::Target(0),
                        counter: stun(),
                        count: Amount::Fixed(1),
                    },
                ),
            ]),
        )
        .with_text("When this creature enters, tap up to one target creature. If an opponent controls that creature, put a stun counter on it."),
    )
}
