use crate::ids::SHRED_MEMORY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Shred Memory: Exile up to four target cards from a single graveyard.
// Transmute {1}{B}{B} ({1}{B}{B}, Discard this card: Search your library for a card with the same mana value as this card, reveal it, put it into your hand, then shuffle. Transmute only as a sorcery.)
pub fn card() -> CardDefinition {
    let card_in_graveyard = || TargetSpec::object(ObjectFilter::card_in_graveyard()).optional();
    CardDefinition::instant(SHRED_MEMORY, "Shred Memory", "{1}{B}")
        .spell(
            vec![
                card_in_graveyard(),
                card_in_graveyard().same_zone_as(0),
                card_in_graveyard().same_zone_as(0),
                card_in_graveyard().same_zone_as(0),
            ],
            Effect::exile(Objects::EachTarget),
        )
        .with_ability(Ability::transmute("{1}{B}{B}"))
}
