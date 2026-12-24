use crate::ids::HALANA_AND_ALENA_PARTNERS;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Halana and Alena, Partners: Reach, first strike. At the beginning of combat on your turn, put X +1/+1 counters on another target creature you control, where X is Halana and Alena's power. That creature gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HALANA_AND_ALENA_PARTNERS,
        "Halana and Alena, Partners",
        "{2}{R}{G}",
        &["Human", "Ranger"],
        2,
        3,
    )
    .legendary()
    .with_keywords(&[Reach, FirstStrike])
    .with_ability(Ability::triggered(
        Trigger::step_begins(Step::BeginningOfCombat, Who::You),
        vec![TargetSpec::creature().you_control().other()],
        Effect::seq(vec![
            Effect::PutCounters {
                on: Objects::Target(0),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Power,
                },
            },
            Effect::gain_keyword(Objects::Target(0), Haste),
        ]),
    ).with_text("At the beginning of combat on your turn, put X +1/+1 counters on another target creature you control, where X is Halana and Alena's power. That creature gains haste until end of turn."))
}
