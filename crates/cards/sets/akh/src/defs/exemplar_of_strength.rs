use crate::helpers::*;
use crate::ids::EXEMPLAR_OF_STRENGTH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Exemplar of Strength: When this creature enters, put three -1/-1 counters on target creature you control.
// Whenever this creature attacks, remove a -1/-1 counter from it. If you do, you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(EXEMPLAR_OF_STRENGTH, "Exemplar of Strength", "{1}{G}", &["Human", "Warrior"], 4, 4).with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(creatures_you_control())],
            put_counters(Objects::Target(0), CounterKind::MinusOneMinusOne, 3),
        )
        .with_text("When this creature enters, put three -1/-1 counters on target creature you control."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::seq(vec![
                Effect::RemoveCounters {
                    from: Objects::This,
                    counter: CounterKind::MinusOneMinusOne,
                    count: Amount::Fixed(1),
                }.named("counters"),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::named("counters"),
                        n: 1,
                    },
                    Effect::gain_life(1),
                ),
            ]),
        )
        .with_text("Whenever this creature attacks, remove a -1/-1 counter from it. If you do, you gain 1 life."),
    )
}
