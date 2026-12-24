use crate::helpers::*;
use crate::ids::MAGMA_SLIVER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Magma Sliver: All Slivers have "{T}: Target Sliver creature gets +X/+0 until end of turn, where X is the number of Slivers on the battlefield."
pub fn card() -> CardDefinition {
    CardDefinition::creature(MAGMA_SLIVER, "Magma Sliver", "{3}{R}", &["Sliver"], 3, 3)
        .with_ability(have(
            of_type("Sliver"),
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::object(creatures_of_type("Sliver"))],
                pump_by(0, number_of("Sliver"), Amount::Fixed(0)),
            )
            .with_text("{T}: Target Sliver creature gets +X/+0 until end of turn, where X is the number of Slivers on the battlefield."),
        ))
}
