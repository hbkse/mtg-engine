use crate::helpers::*;
use crate::ids::RAZORGRASS_INVOKER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Razorgrass Invoker: Vigilance (Attacking doesn't cause this creature to tap.)
// {8}: This creature and up to one other target creature each get +3/+3 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAZORGRASS_INVOKER,
        "Razorgrass Invoker",
        "{3}{G}",
        &["Elf", "Scout"],
        4,
        3,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::activated(
            vec![mana("{8}")],
            vec![TargetSpec::creature().other().optional()],
            Effect::seq(vec![Effect::pump_self(3, 3), Effect::pump(0, 3, 3)]),
        )
        .with_text("{8}: This creature and up to one other target creature each get +3/+3 until end of turn."),
    )
}
