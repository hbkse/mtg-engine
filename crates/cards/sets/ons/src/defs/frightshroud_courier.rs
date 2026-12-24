use crate::helpers::*;
use crate::ids::FRIGHTSHROUD_COURIER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Frightshroud Courier: You may choose not to untap this creature during your untap step.
// {2}{B}, {T}: Target Zombie creature gets +2/+2 and has fear for as long as this creature remains tapped. (It can't be blocked except by artifact creatures and/or black creatures.)
pub fn card() -> CardDefinition {
    courier(
        CardDefinition::creature(
            FRIGHTSHROUD_COURIER,
            "Frightshroud Courier",
            "{2}{B}",
            &["Zombie"],
            2,
            1,
        ),
        "{2}{B}",
        "Zombie",
        Keyword::Fear,
        "{2}{B}, {T}: Target Zombie creature gets +2/+2 and has fear for as long as this creature remains tapped.",
    )
}
