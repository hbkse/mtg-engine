use crate::helpers::*;
use crate::ids::BARTOLOME_DEL_PRESIDIO;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Bartolomé del Presidio: Sacrifice another creature or artifact: Put a +1/+1 counter on Bartolomé del Presidio.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BARTOLOME_DEL_PRESIDIO,
        "Bartolomé del Presidio",
        "{W}{B}",
        &["Vampire", "Knight"],
        2,
        1,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeMatching(
                artifact_or_creature().you_control().other(),
            )],
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("Sacrifice another creature or artifact: Put a +1/+1 counter on Bartolomé del Presidio."),
    )
}
