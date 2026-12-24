use crate::helpers::*;
use crate::ids::TOOK_REAPER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Took Reaper: When this creature dies, the Ring tempts you.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TOOK_REAPER,
        "Took Reaper",
        "{1}{W}",
        &["Halfling", "Peasant"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(Trigger::this_dies(), vec![], Effect::ring_tempts_you())
            .with_text("When this creature dies, the Ring tempts you."),
    )
}
