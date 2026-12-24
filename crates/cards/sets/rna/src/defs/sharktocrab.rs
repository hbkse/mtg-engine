use crate::helpers::*;
use crate::ids::SHARKTOCRAB;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;
// Sharktocrab: {2}{G}{U}: Adapt 1. (If this creature has no +1/+1 counters on it, put a +1/+1 counter on it.)
// Whenever one or more +1/+1 counters are put on this creature, tap target creature an opponent controls. That creature doesn't untap during its controller's next untap step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHARKTOCRAB,
        "Sharktocrab",
        "{2}{G}{U}",
        &["Shark", "Octopus", "Crab"],
        4,
        4,
    )
    .with_ability(
        Ability::activated(vec![mana("{2}{G}{U}")], vec![], Effect::adapt(1))
            .with_text("{2}{G}{U}: Adapt 1."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::counters_put(
                ObjectFilter::attached_self(),
                CounterKind::PlusOnePlusOne,
                Who::Any,
            ),
            vec![TargetSpec::object(opponents_creatures())],
            Effect::seq(vec![
                Effect::Tap(Objects::Target(0)),
                Effect::doesnt_untap_during_next_untap_step(Objects::Target(0), None),
            ]),
        )
        .with_text("Whenever one or more +1/+1 counters are put on this creature, tap target creature an opponent controls. That creature doesn't untap during its controller's next untap step."),
    )
}
