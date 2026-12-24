use crate::ids::SPECTRAL_SNATCHER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::ResolutionCost;

// Spectral Snatcher: Ward—Discard a card. (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player discards a card.)
// Swampcycling {2} ({2}, Discard this card: Search your library for a Swamp card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPECTRAL_SNATCHER,
        "Spectral Snatcher",
        "{4}{B}{B}",
        &["Spirit"],
        6,
        5,
    )
    .with_ability(Ability::ward_with(
        ResolutionCost::Discard { count: 1 },
        "Discard a card.",
    ))
    .with_ability(Ability::typecycling("Swamp", "{2}"))
}
