use crate::ids::WORLD_WEARY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// World-Weary: Enchant creature
// Enchanted creature gets -4/-4.
// Basic landcycling {1}{B} ({1}{B}, Discard this card: Search your library for a basic land card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        WORLD_WEARY,
        "World-Weary",
        "{3}{B}{B}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), -4, -4))
    .with_ability(Ability::typecycling("Basic land", "{1}{B}"))
}
