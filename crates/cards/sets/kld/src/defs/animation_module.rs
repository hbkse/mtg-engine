use crate::helpers::*;
use crate::ids::ANIMATION_MODULE;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Animation Module: Whenever one or more +1/+1 counters are put on a permanent you control, you may pay {1}. If you do, create a 1/1 colorless Servo artifact creature token.
// {3}, {T}: Choose a counter on target permanent or player. Give that permanent or player another counter of that kind.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ANIMATION_MODULE, "Animation Module", "{1}")
        .with_ability(
            Ability::triggered(
                Trigger::counters_put(
                    ObjectFilter::permanent().you_control(),
                    CounterKind::PlusOnePlusOne,
                    Who::Any,
                ),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{1}"),
                        life: 0,
                    },
                    then: Some(Box::new(Effect::create_tokens(token("kld", token_ids::SERVO), 1))),
                    otherwise: None,
                },
            )
            .with_text("Whenever one or more +1/+1 counters are put on a permanent you control, you may pay {1}. If you do, create a 1/1 colorless Servo artifact creature token."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{3}"), Cost::Tap],
                vec![TargetSpec::with_filter(TargetFilter::AnyOf(vec![
                    TargetFilter::Object(ObjectFilter::permanent()),
                    TargetFilter::Player(ControllerFilter::Any),
                ]))],
                Effect::another_counter_of_chosen_kind(0),
            )
            .with_text("{3}, {T}: Choose a counter on target permanent or player. Give that permanent or player another counter of that kind."),
        )
}
