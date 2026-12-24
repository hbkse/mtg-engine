use crate::helpers::*;
use crate::ids::WOELEECHER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Woeleecher: {W}, {T}: Remove a -1/-1 counter from target creature. If you do, you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WOELEECHER, "Woeleecher", "{5}{W}", &["Elemental"], 3, 5).with_ability(
        Ability::activated(
            vec![mana("{W}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::RemoveCounters {
                    from: Objects::Target(0),
                    counter: CounterKind::MinusOneMinusOne,
                    count: Amount::Fixed(1),
                }
                .named("counters"),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::named("counters"),
                        n: 1,
                    },
                    Effect::gain_life(2),
                ),
            ]),
        )
        .with_text(
            "{W}, {T}: Remove a -1/-1 counter from target creature. If you do, you gain 2 life.",
        ),
    )
}
