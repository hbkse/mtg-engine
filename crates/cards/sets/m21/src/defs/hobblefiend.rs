use crate::helpers::*;
use crate::ids::HOBBLEFIEND;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Hobblefiend: Trample (This creature can deal excess combat damage to the player or planeswalker it's attacking.)
// {1}, Sacrifice another creature: Put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HOBBLEFIEND, "Hobblefiend", "{1}{R}", &["Devil"], 2, 1)
        .with_keywords(&[Keyword::Trample])
        .with_ability(
            Ability::activated(
                vec![
                    mana("{1}"),
                    Cost::SacrificeMatching(creatures_you_control().other()),
                ],
                vec![],
                plus_one_counter_on(Objects::This),
            )
            .with_text("{1}, Sacrifice another creature: Put a +1/+1 counter on this creature."),
        )
}
