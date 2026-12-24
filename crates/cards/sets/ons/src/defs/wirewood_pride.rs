use crate::helpers::*;
use crate::ids::WIREWOOD_PRIDE;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Wirewood Pride: Target creature gets +X/+X until end of turn, where X is the number of Elves on the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::instant(WIREWOOD_PRIDE, "Wirewood Pride", "{G}").spell(
        vec![TargetSpec::creature()],
        pump_by(0, number_of("Elf"), number_of("Elf")),
    )
}
