use crate::helpers::*;
use crate::ids::JESKAI_BARRICADE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Jeskai Barricade: Flash (You may cast this spell any time you could cast an instant.)
// Defender
// When this creature enters, you may return another target creature you control to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JESKAI_BARRICADE,
        "Jeskai Barricade",
        "{1}{W}",
        &["Wall"],
        0,
        4,
    )
    .with_keywords(&[Keyword::Flash, Keyword::Defender])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(creatures_you_control().other())],
            Effect::Optional {
                effect: Box::new(Effect::ReturnToHand(Objects::Target(0))),
            },
        )
        .with_text("When this creature enters, you may return another target creature you control to its owner's hand."),
    )
}
