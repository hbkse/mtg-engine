use crate::helpers::*;
use crate::ids::FLAMESTICK_COURIER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Flamestick Courier: You may choose not to untap this creature during your untap step.
// {2}{R}, {T}: Target Goblin creature gets +2/+2 and has haste for as long as this creature remains tapped.
pub fn card() -> CardDefinition {
    courier(
        CardDefinition::creature(
            FLAMESTICK_COURIER,
            "Flamestick Courier",
            "{2}{R}",
            &["Goblin"],
            2,
            1,
        ),
        "{2}{R}",
        "Goblin",
        Keyword::Haste,
        "{2}{R}, {T}: Target Goblin creature gets +2/+2 and has haste for as long as this creature remains tapped.",
    )
}
