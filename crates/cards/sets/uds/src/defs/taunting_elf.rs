use crate::helpers::*;
use crate::ids::TAUNTING_ELF;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Taunting Elf: All creatures able to block this creature do so.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TAUNTING_ELF, "Taunting Elf", "{G}", &["Elf"], 0, 1).with_ability(
        restricted(
            ObjectFilter::attached_self(),
            Restriction::AllAbleToBlockDoSo,
        ),
    )
}
