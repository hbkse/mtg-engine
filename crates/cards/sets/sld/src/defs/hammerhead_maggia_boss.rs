use crate::helpers::*;
use crate::ids::HAMMERHEAD_MAGGIA_BOSS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Hammerhead, Maggia Boss: Sacrifice another creature or artifact: Put a +1/+1 counter on Hammerhead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HAMMERHEAD_MAGGIA_BOSS,
        "Hammerhead, Maggia Boss",
        "{1}{B}",
        &["Human", "Rogue", "Villain"],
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
        .with_text("Sacrifice another creature or artifact: Put a +1/+1 counter on Hammerhead."),
    )
}
