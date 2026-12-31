use crate::helpers::*;
use crate::ids::FALLAJI_VANGUARD;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Fallaji Vanguard: First strike
// Whenever this creature or another creature you control enters, target creature gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FALLAJI_VANGUARD,
        "Fallaji Vanguard",
        "{2}{R}{W}",
        &["Human", "Soldier"],
        2,
        3,
    )
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(
        Ability::triggered(
            Trigger::enters(this_or(creatures_you_control())),
            vec![TargetSpec::creature()],
            Effect::pump(0, 2, 0),
        )
        .with_text("Whenever this creature or another creature you control enters, target creature gets +2/+0 until end of turn."),
    )
}
