use crate::helpers::*;
use crate::ids::QUARKS_BAR;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType::Red;

// Quark's Bar: This land enters tapped unless you control two or more other lands.
// When this land enters untapped, choose one —
// • This land deals 1 damage to each opponent.
// • Surveil 1.
// {T}: Add {R}.
pub fn card() -> CardDefinition {
    trk_outpost(
        QUARKS_BAR,
        "Quark's Bar",
        Red,
        vec![
            (vec![], damage_each_opponent(1)),
            (vec![], Effect::surveil(1)),
        ],
    )
}
