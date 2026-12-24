use crate::ids::SARULFS_PACKMATE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Sarulf's Packmate: When this creature enters, draw a card.
// Foretell {1}{G} (During your turn, you may pay {2} and exile this card from your hand face down. Cast it on a later turn for its foretell cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SARULFS_PACKMATE,
        "Sarulf's Packmate",
        "{3}{G}",
        &["Wolf"],
        3,
        3,
    )
    .with_ability(
        Ability::when_enters(Effect::draw(1)).with_text("When this creature enters, draw a card."),
    )
    .with_ability(Ability::foretell("{1}{G}"))
}
