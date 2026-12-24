use crate::helpers::ice_age::doesnt_untap;
use crate::helpers::*;
use crate::ids::STEEL_DROMEDARY;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Steel Dromedary: This creature enters tapped with two +1/+1 counters on it.
// This creature doesn't untap during your untap step if it has a +1/+1 counter on it.
// At the beginning of combat on your turn, you may move a +1/+1 counter from this creature onto target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(STEEL_DROMEDARY, "Steel Dromedary", "{3}", &["Camel"], 2, 2)
        .also_type(CardType::Artifact)
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(2),
            condition: None,
        }))
        .with_ability(doesnt_untap(
            ObjectFilter::attached_self().with_counter(CounterKind::PlusOnePlusOne),
        ))
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                vec![TargetSpec::creature()],
                may(Effect::MoveCounters {
                    from: Objects::This,
                    to: Objects::Target(0),
                    counter: Some(CounterKind::PlusOnePlusOne),
                    count: Some(Amount::Fixed(1)),
                }),
            )
            .with_text("At the beginning of combat on your turn, you may move a +1/+1 counter from this creature onto target creature."),
        )
}
