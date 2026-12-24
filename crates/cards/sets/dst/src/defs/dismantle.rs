use crate::helpers::*;
use crate::ids::DISMANTLE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::effect::Quantity;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Dismantle: Destroy target artifact. If that artifact had counters on it, put that many +1/+1 counters or charge counters on an artifact you control.
pub fn card() -> CardDefinition {
    // Rule 608.2h: every counter on it, as it last existed.
    let had = || Amount::Quantity {
        of: Objects::Target(0),
        what: Quantity::TotalCounters,
    };
    let put = |counter| Effect::PutCounters {
        on: Objects::named("chosen"),
        counter,
        count: had(),
    };
    CardDefinition::sorcery(DISMANTLE, "Dismantle", "{2}{R}").spell(
        vec![TargetSpec::object(artifact())],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::when(
                Condition::AmountAtLeast {
                    amount: had(),
                    n: 1,
                },
                Effect::seq(vec![
                    Effect::choose_objects(PlayerRef::Controller, artifact().you_control(), 1)
                        .named("chosen"),
                    Effect::ChoiceOf(vec![put(CounterKind::PlusOnePlusOne), put(named("charge"))]),
                ]),
            ),
        ]),
    )
}
