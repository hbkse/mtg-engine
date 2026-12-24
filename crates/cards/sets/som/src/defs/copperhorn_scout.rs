use crate::helpers::*;
use crate::ids::COPPERHORN_SCOUT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Copperhorn Scout: Whenever this creature attacks, untap each other creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        COPPERHORN_SCOUT,
        "Copperhorn Scout",
        "{G}",
        &["Elf", "Scout"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::Untap(Objects::Matching(creatures_you_control().other())),
        )
        .with_text("Whenever this creature attacks, untap each other creature you control."),
    )
}
