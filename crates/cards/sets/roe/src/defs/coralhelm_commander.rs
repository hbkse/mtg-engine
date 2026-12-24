use crate::helpers::*;
use crate::ids::CORALHELM_COMMANDER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Coralhelm Commander: Level up {1} ({1}: Put a level counter on this. Level up only as a sorcery.)
// LEVEL 2-3
// 3/3
// Flying
// LEVEL 4+
// 4/4
// Flying
// Other Merfolk creatures you control get +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CORALHELM_COMMANDER,
        "Coralhelm Commander",
        "{U}{U}",
        &["Merfolk", "Soldier"],
        2,
        2,
    )
    .with_ability(Ability::level_up("{1}"))
    .level_band(2, Some(3), 3, 3, vec![Ability::Keyword(Keyword::Flying)])
    .level_band(
        4,
        None,
        4,
        4,
        vec![
            Ability::Keyword(Keyword::Flying),
            Ability::anthem(creatures_you_control().other().subtype("Merfolk"), 1, 1),
        ],
    )
}
