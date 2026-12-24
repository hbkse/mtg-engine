use crate::ids::CLOUD_COVER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Cloud Cover: Whenever another permanent you control becomes the target of a spell or ability an opponent controls, you may return that permanent to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CLOUD_COVER, "Cloud Cover", "{2}{W}{U}").with_ability(
        Ability::triggered(
            Trigger::targeted(
                ObjectFilter::permanent().you_control().other(),
                Who::Opponent,
            ),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::ReturnToHand(Objects::TriggeringOther)),
            },
        )
        .with_text("Whenever another permanent you control becomes the target of a spell or ability an opponent controls, you may return that permanent to its owner's hand."),
    )
}
