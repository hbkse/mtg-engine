use crate::helpers::*;
use crate::ids::FEDERATION_OUTPOST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType::White;

// Federation Outpost: This land enters tapped unless you control two or more other lands.
// When this land enters untapped, choose one —
// • You gain 2 life.
// • Surveil 1.
// {T}: Add {W}.
pub fn card() -> CardDefinition {
    trk_outpost(
        FEDERATION_OUTPOST,
        "Federation Outpost",
        White,
        vec![(vec![], Effect::gain_life(2)), (vec![], Effect::surveil(1))],
    )
}
