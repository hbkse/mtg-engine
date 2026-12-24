use crate::helpers::*;
use crate::ids::ORBITAL_PLUNGE;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect};
use mtg_engine_core::target::TargetSpec;

// Orbital Plunge: Orbital Plunge deals 6 damage to target creature. If excess damage was dealt this way, create a Lander token. (It's an artifact with "{2}, {T}, Sacrifice this token: Search your library for a basic land card, put it onto the battlefield tapped, then shuffle.")
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ORBITAL_PLUNGE, "Orbital Plunge", "{3}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::damage(6, 0).named("damaged"),
            Effect::when(
                Condition::AmountAtLeast {
                    amount: Amount::excess_named("damaged"),
                    n: 1,
                },
                Effect::create_tokens(token("eoe", token_ids::LANDER), 1),
            ),
        ]),
    )
}
