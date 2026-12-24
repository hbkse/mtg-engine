use crate::helpers::*;
use crate::ids::PEARLSPEAR_COURIER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Pearlspear Courier: You may choose not to untap this creature during your untap step.
// {2}{W}, {T}: Target Soldier creature gets +2/+2 and has vigilance for as long as this creature remains tapped.
pub fn card() -> CardDefinition {
    courier(
        CardDefinition::creature(
            PEARLSPEAR_COURIER,
            "Pearlspear Courier",
            "{2}{W}",
            &["Human", "Soldier"],
            2,
            1,
        ),
        "{2}{W}",
        "Soldier",
        Keyword::Vigilance,
        "{2}{W}, {T}: Target Soldier creature gets +2/+2 and has vigilance for as long as this creature remains tapped.",
    )
}
