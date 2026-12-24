use crate::ids::MIST_RAVEN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Mist Raven: Flying
// When this creature enters, return target creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MIST_RAVEN, "Mist Raven", "{2}{U}{U}", &["Bird"], 2, 2)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature()],
                Effect::ReturnToHand(Objects::Target(0)),
            )
            .with_text("When this creature enters, return target creature to its owner's hand."),
        )
}
