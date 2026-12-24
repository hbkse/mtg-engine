use crate::ids::TEYO_DIAMONDBLADE_MAGE;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Teyo, Diamondblade Mage: Flash When Teyo enters, target permanent you control gains deathtouch until end of turn. Put a +1/+1 counter on it if it's a creature. Put a loyalty counter on it if it's a planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TEYO_DIAMONDBLADE_MAGE,
        "Teyo, Diamondblade Mage",
        "{3}{B}",
        &["Human", "Warlock"],
        3,
        1,
    )
    .legendary()
    .with_keywords(&[Flash])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::permanent().you_control()],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::Target(0), Deathtouch),
                Effect::when(
                    Condition::Matches {
                        what: Objects::Target(0),
                        filter: ObjectFilter::creature(),
                    },
                    Effect::PutCounters {
                        on: Objects::Target(0),
                        counter: CounterKind::PlusOnePlusOne,
                        count: Amount::Fixed(1),
                    },
                ),
                Effect::when(
                    Condition::Matches {
                        what: Objects::Target(0),
                        filter: ObjectFilter::permanent().with_type(CardType::Planeswalker),
                    },
                    Effect::PutCounters {
                        on: Objects::Target(0),
                        counter: CounterKind::Loyalty,
                        count: Amount::Fixed(1),
                    },
                ),
            ]),
        )
        .with_text("When Teyo enters, target permanent you control gains deathtouch until end of turn. Put a +1/+1 counter on it if it's a creature. Put a loyalty counter on it if it's a planeswalker."),
    )
}
