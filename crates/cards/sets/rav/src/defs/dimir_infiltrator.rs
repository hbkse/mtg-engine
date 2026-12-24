use crate::ids::DIMIR_INFILTRATOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Dimir Infiltrator: This creature can't be blocked.
// Transmute {1}{U}{B} ({1}{U}{B}, Discard this card: Search your library for a card with the same mana value as this card, reveal it, put it into your hand, then shuffle. Transmute only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DIMIR_INFILTRATOR,
        "Dimir Infiltrator",
        "{U}{B}",
        &["Spirit"],
        1,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlocked,
    }))
    .with_ability(Ability::transmute("{1}{U}{B}"))
}
