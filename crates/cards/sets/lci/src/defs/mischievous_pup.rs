use crate::ids::MISCHIEVOUS_PUP;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Mischievous Pup: Flash. When this creature enters, return up to one other target permanent you control to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MISCHIEVOUS_PUP, "Mischievous Pup", "{2}{W}", &["Dog"], 3, 1)
        .with_keywords(&[Flash])
        .with_ability(Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::permanent().you_control().other().optional()],
            Effect::ReturnToHand(Objects::Target(0)),
        ).with_text("When this creature enters, return up to one other target permanent you control to its owner's hand."))
}
