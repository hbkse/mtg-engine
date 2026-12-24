use crate::helpers::*;
use crate::ids::NULL_CHAMPION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Null Champion: Level up {3} ({3}: Put a level counter on this. Level up only as a sorcery.)
// LEVEL 1-3
// 4/2
// LEVEL 4+
// 7/3
// {B}: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NULL_CHAMPION,
        "Null Champion",
        "{1}{B}",
        &["Zombie", "Warrior"],
        1,
        1,
    )
    .with_ability(Ability::level_up("{3}"))
    .level_band(1, Some(3), 4, 2, vec![])
    .level_band(
        4,
        None,
        7,
        3,
        vec![
            Ability::activated(vec![mana("{B}")], vec![], Effect::regenerate(Objects::This))
                .with_text("{B}: Regenerate this creature."),
        ],
    )
}
