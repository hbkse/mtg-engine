use crate::helpers::*;
use crate::ids::TEYO_LIGHTSHIELD_EXPERT;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Teyo, Lightshield Expert: Flash
// When Teyo enters, target permanent you control gains hexproof until end of turn. Put a +1/+1 counter on it if it's a creature. Put a loyalty counter on it if it's a planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TEYO_LIGHTSHIELD_EXPERT,
        "Teyo, Lightshield Expert",
        "{1}{W}",
        &["Human", "Cleric"],
        1,
        1,
    )
    .legendary()
    .with_keywords(&[Flash])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::permanent().you_control()],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::Target(0), Hexproof),
                Effect::when(
                    Condition::Matches {
                        what: Objects::Target(0),
                        filter: ObjectFilter::creature(),
                    },
                    plus_one_counter(Objects::Target(0)),
                ),
                Effect::when(
                    Condition::Matches {
                        what: Objects::Target(0),
                        filter: ObjectFilter::permanent().with_type(Planeswalker),
                    },
                    Effect::PutCounters {
                        on: Objects::Target(0),
                        counter: CounterKind::Loyalty,
                        count: Amount::Fixed(1),
                    },
                ),
            ]),
        )
        .with_text("When Teyo enters, target permanent you control gains hexproof until end of turn. Put a +1/+1 counter on it if it's a creature. Put a loyalty counter on it if it's a planeswalker."),
    )
}
