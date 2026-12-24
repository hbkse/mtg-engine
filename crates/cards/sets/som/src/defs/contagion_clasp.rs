use crate::helpers::*;
use crate::ids::CONTAGION_CLASP;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Contagion Clasp: When this artifact enters, put a -1/-1 counter on target creature.
// {4}, {T}: Proliferate. (Choose any number of permanents and/or players, then give each another counter of each kind already there.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CONTAGION_CLASP, "Contagion Clasp", "{2}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature()],
                put_counters(Objects::Target(0), CounterKind::MinusOneMinusOne, 1),
            )
            .with_text("When this artifact enters, put a -1/-1 counter on target creature."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{4}"), Cost::Tap],
                vec![],
                Effect::Proliferate,
            )
            .with_text("{4}, {T}: Proliferate. (Choose any number of permanents and/or players, then give each another counter of each kind already there.)"),
        )
}
