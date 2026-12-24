use crate::helpers::*;
use crate::ids::UBUL_SAR_GATEKEEPERS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ubul Sar Gatekeepers: When this creature enters, if you control two or more Gates, target creature an opponent controls gets -2/-2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UBUL_SAR_GATEKEEPERS,
        "Ubul Sar Gatekeepers",
        "{3}{B}",
        &["Zombie", "Soldier"],
        2,
        4,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            control_at_least(ObjectFilter::permanent().subtype("Gate"), 2),
            vec![TargetSpec::object(opponents_creature())],
            Effect::pump(0, -2, -2),
        )
        .with_text("When this creature enters, if you control two or more Gates, target creature an opponent controls gets -2/-2 until end of turn."),
    )
}
