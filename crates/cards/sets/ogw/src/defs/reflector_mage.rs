use crate::helpers::*;
use crate::ids::REFLECTOR_MAGE;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Reflector Mage: When this creature enters, return target creature an opponent controls to its owner's hand. That creature's owner can't cast spells with the same name as that creature until your next turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        REFLECTOR_MAGE,
        "Reflector Mage",
        "{1}{W}{U}",
        &["Human", "Wizard"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(opponents_creature())],
            Effect::seq(vec![
                Effect::ReturnToHand(Objects::Target(0)),
                Effect::UntilYourNextTurn(Box::new(Effect::player_gets(
                    PlayerRef::OwnerOfTarget(0),
                    StaticAbility::CantCast {
                        spells: ObjectFilter::spell().same_name_as_target(0),
                        casters: Who::You,
                    },
                ))),
            ]),
        )
        .with_text("When this creature enters, return target creature an opponent controls to its owner's hand. That creature's owner can't cast spells with the same name as that creature until your next turn."),
    )
}
