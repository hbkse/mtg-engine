use crate::helpers::*;
use crate::ids::WRETCHED_ANURID;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Wretched Anurid: Whenever another creature enters, you lose 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WRETCHED_ANURID,
        "Wretched Anurid",
        "{1}{B}",
        &["Zombie", "Frog", "Beast"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::creature().other()),
            vec![],
            lose(1, PlayerRef::Controller),
        )
        .with_text("Whenever another creature enters, you lose 1 life."),
    )
}
