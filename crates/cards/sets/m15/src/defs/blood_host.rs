use crate::helpers::*;
use crate::ids::BLOOD_HOST;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Blood Host: {1}{B}, Sacrifice another creature: Put a +1/+1 counter on this creature and you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BLOOD_HOST, "Blood Host", "{3}{B}{B}", &["Vampire"], 3, 3).with_ability(
        Ability::activated(
            vec![
                mana("{1}{B}"),
                Cost::SacrificeMatching(creatures_you_control().other()),
            ],
            vec![],
            Effect::seq(vec![
                Effect::plus_one_counters_on_self(1),
                Effect::gain_life(2),
            ]),
        )
        .with_text("{1}{B}, Sacrifice another creature: Put a +1/+1 counter on this creature and you gain 2 life."),
    )
}
