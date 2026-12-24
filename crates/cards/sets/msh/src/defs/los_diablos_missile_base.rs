use crate::helpers::*;
use crate::ids::LOS_DIABLOS_MISSILE_BASE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Los Diablos Missile Base: This land enters tapped. When this land enters, you gain 1 life. {T}: Add {R} or {G}.
pub fn card() -> CardDefinition {
    gain_land(
        LOS_DIABLOS_MISSILE_BASE,
        "Los Diablos Missile Base",
        [Red, Green],
    )
}
