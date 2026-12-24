use crate::helpers::*;
use crate::ids::PENREGON_STRONGBULL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Penregon Strongbull: {1}, Sacrifice an artifact: This creature gets +1/+1 until end of turn and deals 1 damage to each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PENREGON_STRONGBULL,
        "Penregon Strongbull",
        "{2}{R}",
        &["Minotaur"],
        2,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}"),
                Cost::SacrificeMatching(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .you_control(),
                ),
            ],
            vec![],
            Effect::seq(vec![Effect::pump_self(1, 1), damage_each_opponent(1)]),
        )
        .with_text("{1}, Sacrifice an artifact: This creature gets +1/+1 until end of turn and deals 1 damage to each opponent."),
    )
}
