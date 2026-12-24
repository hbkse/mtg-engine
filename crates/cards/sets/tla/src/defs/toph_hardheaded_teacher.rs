use crate::helpers::*;
use crate::ids::TOPH_HARDHEADED_TEACHER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Toph, Hardheaded Teacher: When Toph enters, you may discard a card. If you do, return target instant or sorcery card from your graveyard to your hand.
// Whenever you cast a spell, earthbend 1. If that spell is a Lesson, put an additional +1/+1 counter on that land. (Target land you control becomes a 0/0 creature with haste that's still a land. Put a +1/+1 counter on it. When it dies or is exiled, return it to the battlefield tapped.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TOPH_HARDHEADED_TEACHER,
        "Toph, Hardheaded Teacher",
        "{2}{R}{G}",
        &["Human", "Warrior", "Ally"],
        3,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(instant_or_sorcery_in_your_graveyard())],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Discard { count: 1 },
                then: Some(Box::new(Effect::ReturnToHand(Objects::Target(0)))),
                otherwise: None,
            },
        )
        .with_text("When Toph enters, you may discard a card. If you do, return target instant or sorcery card from your graveyard to your hand."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell()),
            vec![land_you_control()],
            Effect::seq(vec![
                Effect::earthbend(0, 1),
                Effect::when(
                    Condition::Matches {
                        what: Objects::Triggering,
                        filter: ObjectFilter::spell().subtype("Lesson"),
                    },
                    plus_counter(0),
                ),
            ]),
        )
        .with_text("Whenever you cast a spell, earthbend 1. If that spell is a Lesson, put an additional +1/+1 counter on that land. (Target land you control becomes a 0/0 creature with haste that's still a land. Put a +1/+1 counter on it. When it dies or is exiled, return it to the battlefield tapped.)"),
    )
}
