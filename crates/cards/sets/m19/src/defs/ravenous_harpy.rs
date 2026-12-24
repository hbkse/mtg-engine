use crate::helpers::*;
use crate::ids::RAVENOUS_HARPY;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Ravenous Harpy: Flying
// {1}, Sacrifice another creature: Put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RAVENOUS_HARPY, "Ravenous Harpy", "{2}{B}", &["Harpy"], 1, 2)
        .with_keywords(&[Flying])
        .with_ability(
            Ability::activated(
                vec![
                    mana("{1}"),
                    Cost::SacrificeMatching(creatures_you_control().other()),
                ],
                vec![],
                Effect::plus_one_counters_on_self(1),
            )
            .with_text("{1}, Sacrifice another creature: Put a +1/+1 counter on this creature."),
        )
}
