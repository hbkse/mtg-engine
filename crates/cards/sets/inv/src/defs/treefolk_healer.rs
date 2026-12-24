use crate::helpers::*;
use crate::ids::TREEFOLK_HEALER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::TargetSpec;

// Treefolk Healer: {2}{W}, {T}: Prevent the next 2 damage that would be dealt to any target this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TREEFOLK_HEALER,
        "Treefolk Healer",
        "{4}{G}",
        &["Treefolk", "Cleric"],
        2,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{W}"), Cost::Tap],
            vec![TargetSpec::any_target()],
            Effect::prevent_next_damage_to_target(0, Amount::Fixed(2)),
        )
        .with_text(
            "{2}{W}, {T}: Prevent the next 2 damage that would be dealt to any target this turn.",
        ),
    )
}
