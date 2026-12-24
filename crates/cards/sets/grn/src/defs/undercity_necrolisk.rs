use crate::helpers::*;
use crate::ids::UNDERCITY_NECROLISK;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Menace};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Undercity Necrolisk: {1}, Sacrifice another creature: Put a +1/+1 counter on this creature. It gains menace until end of turn. Activate only as a sorcery. (It can't be blocked except by two or more creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UNDERCITY_NECROLISK,
        "Undercity Necrolisk",
        "{3}{B}",
        &["Zombie", "Lizard"],
        3,
        3,
    )
    .with_ability(
        Ability::activated_sorcery(
            vec![
                mana("{1}"),
                Cost::SacrificeMatching(creatures_you_control().other()),
            ],
            vec![],
            Effect::seq(vec![
                plus_one_counter(Objects::This),
                Effect::gain_keyword(Objects::This, Menace),
            ]),
        )
        .with_text("{1}, Sacrifice another creature: Put a +1/+1 counter on this creature. It gains menace until end of turn. Activate only as a sorcery."),
    )
}
