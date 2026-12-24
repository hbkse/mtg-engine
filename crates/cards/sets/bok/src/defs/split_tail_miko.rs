use crate::helpers::*;
use crate::ids::SPLIT_TAIL_MIKO;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Split-Tail Miko: {W}, {T}: Prevent the next 2 damage that would be dealt to any target this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPLIT_TAIL_MIKO,
        "Split-Tail Miko",
        "{1}{W}",
        &["Fox", "Cleric"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{W}"), Cost::Tap],
            vec![TargetSpec::any_target()],
            Effect::prevent_next_damage_to_target(0, Amount::Fixed(2)),
        )
        .with_text(
            "{W}, {T}: Prevent the next 2 damage that would be dealt to any target this turn.",
        ),
    )
}
