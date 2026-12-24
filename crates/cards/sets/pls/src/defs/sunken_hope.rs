use crate::ids::SUNKEN_HOPE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};
use mtg_engine_core::turn::Step;

// Sunken Hope: At the beginning of each player's upkeep, that player returns a creature they control to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SUNKEN_HOPE, "Sunken Hope", "{3}{U}{U}").with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::Upkeep, Who::Any),
            vec![],
            Effect::seq(vec![
                Effect::choose_objects(
                    PlayerRef::Triggering,
                    ObjectFilter::creature().controlled_by(ControllerFilter::TriggeringPlayer),
                    1,
                ).named("chosen"),
                Effect::ReturnToHand(Objects::named("chosen")),
            ]),
        )
        .with_text("At the beginning of each player's upkeep, that player returns a creature they control to its owner's hand."),
    )
}
