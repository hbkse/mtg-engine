use crate::ids::BRIMSTONE_MAGE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Brimstone Mage: Level up {3}{R} ({3}{R}: Put a level counter on this. Level up only as a sorcery.)
// LEVEL 1-2
// 2/3
// {T}: This creature deals 1 damage to any target.
// LEVEL 3+
// 2/4
// {T}: This creature deals 3 damage to any target.
pub fn card() -> CardDefinition {
    let ping = |n: i32| {
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::any_target()],
            Effect::damage(n, 0),
        )
        .with_text(&format!(
            "{{T}}: This creature deals {n} damage to any target."
        ))
    };
    CardDefinition::creature(
        BRIMSTONE_MAGE,
        "Brimstone Mage",
        "{2}{R}",
        &["Human", "Shaman"],
        2,
        2,
    )
    .with_ability(Ability::level_up("{3}{R}"))
    .level_band(1, Some(2), 2, 3, vec![ping(1)])
    .level_band(3, None, 2, 4, vec![ping(3)])
}
