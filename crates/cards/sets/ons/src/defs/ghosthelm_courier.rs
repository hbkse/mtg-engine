use crate::helpers::*;
use crate::ids::GHOSTHELM_COURIER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Ghosthelm Courier: You may choose not to untap this creature during your untap step.
// {2}{U}, {T}: Target Wizard creature gets +2/+2 and has shroud for as long as this creature remains tapped. (It can't be the target of spells or abilities.)
pub fn card() -> CardDefinition {
    courier(
        CardDefinition::creature(
            GHOSTHELM_COURIER,
            "Ghosthelm Courier",
            "{2}{U}",
            &["Human", "Wizard"],
            2,
            1,
        ),
        "{2}{U}",
        "Wizard",
        Keyword::Shroud,
        "{2}{U}, {T}: Target Wizard creature gets +2/+2 and has shroud for as long as this creature remains tapped.",
    )
}
