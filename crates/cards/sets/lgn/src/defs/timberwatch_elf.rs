use crate::helpers::*;
use crate::ids::TIMBERWATCH_ELF;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Timberwatch Elf: {T}: Target creature gets +X/+X until end of turn, where X is the number of Elves on the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TIMBERWATCH_ELF, "Timberwatch Elf", "{2}{G}", &["Elf"], 1, 2)
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::creature()],
                pump_by(0, number_of("Elf"), number_of("Elf")),
            )
            .with_text("{T}: Target creature gets +X/+X until end of turn, where X is the number of Elves on the battlefield."),
        )
}
