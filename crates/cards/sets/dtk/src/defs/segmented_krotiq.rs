use crate::ids::SEGMENTED_KROTIQ;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Segmented Krotiq: Megamorph {6}{G} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its megamorph cost and put a +1/+1 counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SEGMENTED_KROTIQ,
        "Segmented Krotiq",
        "{5}{G}",
        &["Insect"],
        6,
        5,
    )
    .with_ability(Ability::megamorph("{6}{G}"))
}
