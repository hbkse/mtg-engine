use crate::helpers::*;
use crate::ids::CONTAGION_ENGINE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Contagion Engine: When this artifact enters, put a -1/-1 counter on each creature target player controls.
// {4}, {T}: Proliferate twice. (Choose any number of permanents and/or players, then give each another counter of each kind already there. Then do it again.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CONTAGION_ENGINE, "Contagion Engine", "{6}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::player()],
                put_counters(
                    Objects::Matching(ObjectFilter::creature().controlled_by_target(0)),
                    CounterKind::MinusOneMinusOne,
                    1,
                ),
            )
            .with_text("When this artifact enters, put a -1/-1 counter on each creature target player controls."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{4}"), Cost::Tap],
                vec![],
                Effect::seq(vec![Effect::Proliferate, Effect::Proliferate]),
            )
            .with_text("{4}, {T}: Proliferate twice. (Choose any number of permanents and/or players, then give each another counter of each kind already there. Then do it again.)"),
        )
}
