use crate::helpers::*;
use crate::ids::ICATIAN_LIEUTENANT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Icatian Lieutenant: {1}{W}: Target Soldier creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ICATIAN_LIEUTENANT,
        "Icatian Lieutenant",
        "{W}{W}",
        &["Human", "Soldier"],
        1,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{W}")],
            vec![TargetSpec::object(
                ObjectFilter::creature().subtype("Soldier"),
            )],
            Effect::pump(0, 1, 0),
        )
        .with_text("{1}{W}: Target Soldier creature gets +1/+0 until end of turn."),
    )
}
