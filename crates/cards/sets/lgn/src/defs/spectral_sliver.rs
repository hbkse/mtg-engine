use crate::helpers::*;
use crate::ids::SPECTRAL_SLIVER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Spectral Sliver: All Sliver creatures have "{2}: This creature gets +1/+1 until end of turn."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPECTRAL_SLIVER,
        "Spectral Sliver",
        "{2}{B}",
        &["Sliver", "Spirit"],
        2,
        2,
    )
    .with_ability(have(
        creatures_of_type("Sliver"),
        Ability::activated(vec![mana("{2}")], vec![], Effect::pump_self(1, 1))
            .with_text("{2}: This creature gets +1/+1 until end of turn."),
    ))
}
