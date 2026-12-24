use crate::ids::ASH_BARRENS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Ash Barrens: {T}: Add {C}.
// Basic landcycling {1} ({1}, Discard this card: Search your library for a basic land card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::land(ASH_BARRENS, "Ash Barrens")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(Ability::typecycling("Basic land", "{1}"))
}
