use crate::ids::GETAWAY_CAR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Getaway Car: Haste
// Whenever this Vehicle attacks or blocks, return up to one target creature that crewed it this turn to its owner's hand.
// Crew 1
pub fn card() -> CardDefinition {
    CardDefinition::artifact(GETAWAY_CAR, "Getaway Car", "{3}")
        .with_subtypes(&["Vehicle"])
        .with_pt(4, 3)
        .with_keywords(&[Keyword::Haste])
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![
                    Trigger::this_attacks(),
                    Trigger::Blocks {
                        what: ObjectFilter::attached_self(),
                        each_creature: false,
                        blocked: None,
                    },
                ]),
                vec![TargetSpec::object(ObjectFilter::creature().crewed_source()).optional()],
                Effect::ReturnToHand(Objects::Target(0)),
            )
            .with_text("Whenever this Vehicle attacks or blocks, return up to one target creature that crewed it this turn to its owner's hand."),
        )
        .with_ability(Ability::crew(1))
}
