use crate::helpers::*;
use crate::ids::MYRIAD_CONSTRUCT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Myriad Construct: Kicker {3}
// If this creature was kicked, it enters with a +1/+1 counter on it for each nonbasic land your opponents control.
// When this creature becomes the target of a spell, sacrifice it and create a number of 1/1 colorless Construct artifact creature tokens equal to its power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MYRIAD_CONSTRUCT, "Myriad Construct", "{4}", &["Construct"], 4, 4)
        .also_type(CardType::Artifact)
        .with_ability(Ability::kicker("{3}"))
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: count(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .not_supertype(Supertype::Basic)
                    .opponent_controls(),
            ),
            condition: Some(Condition::Kicked),
        }))
        .with_ability(
            Ability::triggered(
                Trigger::On(
                    EventFilter::new(EventKind::Targeted)
                        .object(ObjectFilter::attached_self())
                        .by(Who::Any)
                        .with(EventPredicate::TargetedByAbility(false)),
                ),
                vec![],
                Effect::seq(vec![
                    Effect::create_tokens_for(
                        mtg_engine_core::effect::PlayerRef::Controller,
                        token("znr", token_ids::CONSTRUCT_1_1_COLORLESS_ARTIFACT),
                        Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::Power,
                        },
                    ),
                    Effect::sacrifice(Objects::Matching(ObjectFilter::attached_self())),
                ]),
            )
            .with_text("When this creature becomes the target of a spell, sacrifice it and create a number of 1/1 colorless Construct artifact creature tokens equal to its power."),
        )
}
