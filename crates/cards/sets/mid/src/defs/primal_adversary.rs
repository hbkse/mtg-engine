use crate::helpers::cost;
use crate::ids::PRIMAL_ADVERSARY;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CharacteristicChanges, Effect, Objects, PlayerRef, ResolutionCost,
};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Primal Adversary: Trample
// When this creature enters, you may pay {1}{G} any number of times. When you pay this cost one or more times, put that many +1/+1 counters on this creature, then up to that many target lands you control become 3/3 Wolf creatures with haste that are still lands.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PRIMAL_ADVERSARY, "Primal Adversary", "{2}{G}", &["Wolf"], 4, 3)
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::ManaAnyNumberOfTimes(cost("{1}{G}")),
                then: Some(Box::new(Effect::ReflexiveTrigger {
                    targets: vec![TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Land).you_control()).up_to(Amount::X)],
                    effect: Box::new(Effect::seq(vec![
                        Effect::PutCounters {
                            on: Objects::This,
                            counter: CounterKind::PlusOnePlusOne,
                            count: Amount::X,
                        },
                        Effect::Continuous {
                            what: Objects::EachTarget,
                            kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                                add_types: vec![CardType::Creature],
                                add_subtypes: vec!["Wolf".into()],
                                set_base_pt: Some((3, 3)),
                                add_abilities: vec![Ability::Keyword(Keyword::Haste)],
                                ..Default::default()
                            }),
                            until_end_of_turn: false,
                        },
                    ])),
                })),
                otherwise: None,
            },
        )
        .with_text("When this creature enters, you may pay {1}{G} any number of times. When you pay this cost one or more times, put that many +1/+1 counters on this creature, then up to that many target lands you control become 3/3 Wolf creatures with haste that are still lands."),
    )
}
