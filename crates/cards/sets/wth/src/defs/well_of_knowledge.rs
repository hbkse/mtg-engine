use crate::helpers::*;
use crate::ids::WELL_OF_KNOWLEDGE;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Activator};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::turn::Step;

// Well of Knowledge: {2}: Draw a card. Any player may activate this ability but only during their draw step.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(WELL_OF_KNOWLEDGE, "Well of Knowledge", "{3}").with_ability(
        Ability::Activated(ActivatedAbility {
            condition: Some(Condition::All(vec![
                Condition::YourTurn,
                Condition::DuringStep(Step::Draw),
            ])),
            ..ActivatedAbility::new(vec![mana("{2}")], vec![], Effect::draw(1))
        })
        .activated_by(Activator::AnyPlayer)
        .with_text("{2}: Draw a card. Any player may activate this ability but only during their draw step."),
    )
}
