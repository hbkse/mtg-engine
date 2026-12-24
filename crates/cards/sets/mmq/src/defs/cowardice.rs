use crate::ids::COWARDICE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Cowardice: Whenever a creature becomes the target of a spell or ability, return that creature to its owner's hand. (It won't be affected by the spell or ability.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(COWARDICE, "Cowardice", "{3}{U}{U}").with_ability(
        Ability::triggered(
            Trigger::targeted(ObjectFilter::creature(), Who::Any),
            vec![],
            Effect::ReturnToHand(Objects::TriggeringOther),
        )
        .with_text("Whenever a creature becomes the target of a spell or ability, return that creature to its owner's hand."),
    )
}
