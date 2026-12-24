use crate::helpers::cost;
use crate::ids::SPECTRAL_ADVERSARY;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Spectral Adversary: Flash
// Flying
// When this creature enters, you may pay {1}{U} any number of times. When you pay this cost one or more times, put that many +1/+1 counters on this creature, then up to that many other target artifacts, creatures, and/or enchantments phase out.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SPECTRAL_ADVERSARY, "Spectral Adversary", "{1}{U}", &["Spirit"], 2, 1)
    .with_keywords(&[Keyword::Flash, Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::ManaAnyNumberOfTimes(cost("{1}{U}")),
                then: Some(Box::new(Effect::ReflexiveTrigger {
                    targets: vec![TargetSpec::object(
                        ObjectFilter::permanent()
                            .any_type(&[CardType::Artifact, CardType::Creature, CardType::Enchantment])
                            .other(),
                    )
                    .up_to(Amount::X)],
                    effect: Box::new(Effect::seq(vec![
                        Effect::PutCounters {
                            on: Objects::This,
                            counter: CounterKind::PlusOnePlusOne,
                            count: Amount::X,
                        },
                        Effect::phase_out(Objects::EachTarget),
                    ])),
                })),
                otherwise: None,
            },
        )
        .with_text("When this creature enters, you may pay {1}{U} any number of times. When you pay this cost one or more times, put that many +1/+1 counters on this creature, then up to that many other target artifacts, creatures, and/or enchantments phase out."),
    )
}
