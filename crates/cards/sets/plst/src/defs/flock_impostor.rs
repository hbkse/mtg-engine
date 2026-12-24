use crate::ids::FLOCK_IMPOSTOR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Flock Impostor: Changeling (This card is every creature type.)
// Flash
// Flying
// When this creature enters, return up to one other target creature you control to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLOCK_IMPOSTOR,
        "Flock Impostor",
        "{2}{W}",
        &["Shapeshifter"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Changeling, Keyword::Flash, Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().you_control().other().optional()],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("When this creature enters, return up to one other target creature you control to its owner's hand."),
    )
}
