use crate::helpers::*;
use crate::ids::KITHKIN_SHIELDDARE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Kithkin Shielddare: {W}, {T}: Target blocking creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KITHKIN_SHIELDDARE,
        "Kithkin Shielddare",
        "{1}{W}",
        &["Kithkin", "Soldier"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{W}"), Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::creature().is_blocking())],
            Effect::pump(0, 2, 2),
        )
        .with_text("{W}, {T}: Target blocking creature gets +2/+2 until end of turn."),
    )
}
