use crate::helpers::*;
use crate::ids::THE_FAIR_BASILICA;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::White;

// The Fair Basilica: This land enters tapped.
// {T}: Add {W}.
// {1}{W}, {T}, Sacrifice this land: Draw a card.
pub fn card() -> CardDefinition {
    sphere_land(THE_FAIR_BASILICA, "The Fair Basilica", White)
}
