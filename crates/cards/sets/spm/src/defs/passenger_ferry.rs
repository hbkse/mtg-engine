use crate::helpers::*;
use crate::ids::PASSENGER_FERRY;
use mtg_engine_core::ability::{Ability, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Passenger Ferry: Whenever this Vehicle attacks, you may pay {U}. When you do, another target attacking creature can't be blocked this turn.
// Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(PASSENGER_FERRY, "Passenger Ferry", "{3}")
        .with_subtypes(&["Vehicle"])
        .with_pt(4, 3)
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{U}"),
                        life: 0,
                    },
                    then: Some(Box::new(Effect::ReflexiveTrigger {
                        targets: vec![TargetSpec::object(
                            ObjectFilter::creature().attacking().other(),
                        )],
                        effect: Box::new(Effect::restrict(
                            Objects::Target(0),
                            Restriction::CantBeBlocked,
                        )),
                    })),
                    otherwise: None,
                },
            )
            .with_text("Whenever this Vehicle attacks, you may pay {U}. When you do, another target attacking creature can't be blocked this turn."),
        )
        .with_ability(Ability::crew(2))
}
