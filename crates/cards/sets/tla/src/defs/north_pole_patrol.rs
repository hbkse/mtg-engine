use crate::helpers::*;
use crate::ids::NORTH_POLE_PATROL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// North Pole Patrol: {T}: Untap another target permanent you control.
// Waterbend {3}, {T}: Tap target creature an opponent controls. (While paying a waterbend cost, you can tap your artifacts and creatures to help. Each one pays for {1}.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NORTH_POLE_PATROL,
        "North Pole Patrol",
        "{2}{U}",
        &["Human", "Soldier", "Ally"],
        2,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::permanent().you_control().other()],
            Effect::Untap(Objects::Target(0)),
        )
        .with_text("{T}: Untap another target permanent you control."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::waterbend("{3}"), Cost::Tap],
            vec![TargetSpec::object(opponents_creature())],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("Waterbend {3}, {T}: Tap target creature an opponent controls."),
    )
}
