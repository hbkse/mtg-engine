use crate::helpers::*;
use crate::ids::GORE_VASSAL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Gore Vassal: Sacrifice this creature: Put a -1/-1 counter on target creature. Then if that creature's toughness is 1 or greater, regenerate it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GORE_VASSAL,
        "Gore Vassal",
        "{2}{W}",
        &["Phyrexian", "Dog"],
        2,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                put_counters(Objects::Target(0), CounterKind::MinusOneMinusOne, 1),
                Effect::when(
                    Condition::Matches {
                        what: Objects::Target(0),
                        filter: ObjectFilter::creature().min_toughness(1),
                    },
                    Effect::regenerate(Objects::Target(0)),
                ),
            ]),
        )
        .with_text("Sacrifice this creature: Put a -1/-1 counter on target creature. Then if that creature's toughness is 1 or greater, regenerate it."),
    )
}
