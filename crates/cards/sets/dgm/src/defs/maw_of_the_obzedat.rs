use crate::helpers::*;
use crate::ids::MAW_OF_THE_OBZEDAT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Maw of the Obzedat: Sacrifice a creature: Creatures you control get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAW_OF_THE_OBZEDAT,
        "Maw of the Obzedat",
        "{3}{W}{B}",
        &["Thrull"],
        3,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeMatching(
                ObjectFilter::creature().you_control(),
            )],
            vec![],
            pump_team(1, 1),
        )
        .with_text("Sacrifice a creature: Creatures you control get +1/+1 until end of turn."),
    )
}
