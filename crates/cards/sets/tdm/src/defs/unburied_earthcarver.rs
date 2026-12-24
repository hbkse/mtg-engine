use crate::helpers::*;
use crate::ids::UNBURIED_EARTHCARVER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Unburied Earthcarver: {2}, Sacrifice another creature: Put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UNBURIED_EARTHCARVER,
        "Unburied Earthcarver",
        "{1}{B}",
        &["Human", "Warrior"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{2}"),
                Cost::SacrificeMatching(ObjectFilter::creature().other()),
            ],
            vec![],
            plus_one_counter_on(Objects::This),
        )
        .with_text("{2}, Sacrifice another creature: Put a +1/+1 counter on this creature."),
    )
}
