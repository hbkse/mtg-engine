use crate::helpers::*;
use crate::ids::MANTICORE_OF_THE_GAUNTLET;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Manticore of the Gauntlet: When this creature enters, put a -1/-1 counter on target creature you control. This creature deals 3 damage to target opponent or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MANTICORE_OF_THE_GAUNTLET, "Manticore of the Gauntlet", "{4}{R}", &["Manticore"], 5, 4)
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![
                TargetSpec::object(creatures_you_control()),
                TargetSpec::with_filter(TargetFilter::AnyOf(vec![
                    TargetFilter::Player(ControllerFilter::Opponent),
                    TargetFilter::Object(planeswalker()),
                ])).separate_word(),
            ],
            Effect::seq(vec![
                put_counters(Objects::Target(0), CounterKind::MinusOneMinusOne, 1),
                Effect::damage(3, 1),
            ]),
        )
        .with_text("When this creature enters, put a -1/-1 counter on target creature you control. This creature deals 3 damage to target opponent or planeswalker."),
    )
}
