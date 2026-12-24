use crate::ids::HAVOC_EATER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects};
use mtg_engine_core::mechanics::goad::GOADED;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Havoc Eater: Flying
// When this creature enters, for each opponent, goad up to one target creature that opponent controls. Put X +1/+1 counters on this creature, where X is the total power of creatures goaded this way.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HAVOC_EATER, "Havoc Eater", "{5}{R}{R}", &["Elemental"], 3, 3)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature().opponent_controls().optional()],
                Effect::seq(vec![
                    Effect::goad(Objects::Target(0)),
                    Effect::PutCounters {
                        on: Objects::This,
                        counter: CounterKind::PlusOnePlusOne,
                        count: Amount::Aggregate {
                            over: Objects::named(GOADED),
                            what: Aggregate::TotalPower,
                        },
                    },
                ]),
            )
            .with_text("When this creature enters, for each opponent, goad up to one target creature that opponent controls. Put X +1/+1 counters on this creature, where X is the total power of creatures goaded this way."),
        )
}
