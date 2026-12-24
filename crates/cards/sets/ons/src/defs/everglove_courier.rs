use crate::helpers::*;
use crate::ids::EVERGLOVE_COURIER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Everglove Courier: You may choose not to untap this creature during your untap step.
// {2}{G}, {T}: Target Elf creature gets +2/+2 and has trample for as long as this creature remains tapped.
pub fn card() -> CardDefinition {
    courier(
        CardDefinition::creature(
            EVERGLOVE_COURIER,
            "Everglove Courier",
            "{2}{G}",
            &["Elf"],
            2,
            1,
        ),
        "{2}{G}",
        "Elf",
        Keyword::Trample,
        "{2}{G}, {T}: Target Elf creature gets +2/+2 and has trample for as long as this creature remains tapped.",
    )
}
