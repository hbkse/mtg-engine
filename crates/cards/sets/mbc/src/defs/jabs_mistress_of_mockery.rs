use crate::helpers::*;
use crate::ids::JABS_MISTRESS_OF_MOCKERY;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Jabs, Mistress of Mockery: If a triggered ability of a permanent you control but don't own triggers, that ability triggers an additional time.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JABS_MISTRESS_OF_MOCKERY,
        "Jabs, Mistress of Mockery",
        "{2}{R}",
        &["Human", "Rogue"],
        2,
        3,
    )
    .legendary()
    // Rule 603.2d. A permanent you don't own is an opponent's (108.3).
    .with_ability(Ability::Static(StaticAbility::TriggersAdditionalTime {
        sources: ObjectFilter::permanent()
            .you_control()
            .owned_by(ControllerFilter::Opponent),
        cause: None,
    }))
}
