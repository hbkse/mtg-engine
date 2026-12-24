use crate::helpers::*;
use crate::ids::KABIRA_VINDICATOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Kabira Vindicator: Level up {2}{W} ({2}{W}: Put a level counter on this. Level up only as a sorcery.)
// LEVEL 2-4
// 3/6
// Other creatures you control get +1/+1.
// LEVEL 5+
// 4/8
// Other creatures you control get +2/+2.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KABIRA_VINDICATOR,
        "Kabira Vindicator",
        "{3}{W}",
        &["Human", "Knight"],
        2,
        4,
    )
    .with_ability(Ability::level_up("{2}{W}"))
    .level_band(
        2,
        Some(4),
        3,
        6,
        vec![Ability::anthem(creatures_you_control().other(), 1, 1)],
    )
    .level_band(
        5,
        None,
        4,
        8,
        vec![Ability::anthem(creatures_you_control().other(), 2, 2)],
    )
}
