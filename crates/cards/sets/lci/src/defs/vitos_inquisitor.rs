use crate::helpers::*;
use crate::ids::VITOS_INQUISITOR;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Vito's Inquisitor: {B}, Sacrifice another creature or artifact: Put a +1/+1 counter on this creature. It gains menace until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VITOS_INQUISITOR,
        "Vito's Inquisitor",
        "{3}{B}",
        &["Vampire", "Knight"],
        3,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{B}"),
                Cost::SacrificeMatching(artifact_or_creature().you_control().other()),
            ],
            vec![],
            Effect::seq(vec![
                plus_one_counter(Objects::This),
                Effect::gain_keyword(Objects::This, Keyword::Menace),
            ]),
        )
        .with_text("{B}, Sacrifice another creature or artifact: Put a +1/+1 counter on this creature. It gains menace until end of turn."),
    )
}
