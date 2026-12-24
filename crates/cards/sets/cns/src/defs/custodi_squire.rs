use crate::ids::CUSTODI_SQUIRE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Custodi Squire: Flying
// Will of the council — When this creature enters, starting with you, each player votes for an artifact, creature, or enchantment card in your graveyard. Return each card with the most votes or tied for most votes to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CUSTODI_SQUIRE,
        "Custodi Squire",
        "{4}{W}",
        &["Spirit", "Cleric"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::vote_for_object(ObjectFilter::card_in_graveyard().you_control().any_type(&[
                CardType::Artifact,
                CardType::Creature,
                CardType::Enchantment,
            ])),
            Effect::ReturnToHand(Objects::MostVoted),
        ]))
        .with_text("Will of the council — When this creature enters, starting with you, each player votes for an artifact, creature, or enchantment card in your graveyard. Return each card with the most votes or tied for most votes to your hand."),
    )
}
