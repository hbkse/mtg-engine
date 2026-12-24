use crate::ids::MIROZEL;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Mirozel: Flying
// When this creature becomes the target of a spell or ability, return this creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MIROZEL, "Mirozel", "{3}{U}", &["Illusion"], 2, 3)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::targeted(ObjectFilter::attached_self(), Who::Any),
                vec![],
                Effect::ReturnToHand(Objects::This),
            )
            .with_text("When this creature becomes the target of a spell or ability, return this creature to its owner's hand."),
        )
}
