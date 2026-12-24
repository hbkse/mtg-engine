use crate::ids::DIMIR_HOUSE_GUARD;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Dimir House Guard: Fear (This creature can't be blocked except by artifact creatures and/or black creatures.)
// Sacrifice a creature: Regenerate this creature.
// Transmute {1}{B}{B} ({1}{B}{B}, Discard this card: Search your library for a card with the same mana value as this card, reveal it, put it into your hand, then shuffle. Transmute only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DIMIR_HOUSE_GUARD,
        "Dimir House Guard",
        "{3}{B}",
        &["Skeleton"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Fear])
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeMatching(ObjectFilter::creature())],
            vec![],
            Effect::regenerate(Objects::This),
        )
        .with_text("Sacrifice a creature: Regenerate this creature."),
    )
    .with_ability(Ability::transmute("{1}{B}{B}"))
}
