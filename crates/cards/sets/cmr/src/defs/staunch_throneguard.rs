use crate::ids::STAUNCH_THRONEGUARD;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef};

// Staunch Throneguard: Vigilance
// When this creature enters, you become the monarch.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STAUNCH_THRONEGUARD,
        "Staunch Throneguard",
        "{5}",
        &["Construct"],
        2,
        5,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::when_enters(Effect::become_monarch(PlayerRef::Controller))
            .with_text("When this creature enters, you become the monarch."),
    )
}
