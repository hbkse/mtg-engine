use crate::helpers::*;
use crate::ids::FLAME_CHAIN_MAULER;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Flame-Chain Mauler: {1}{R}: This creature gets +1/+0 and gains menace until end of turn. (It can't be blocked except by two or more creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLAME_CHAIN_MAULER,
        "Flame-Chain Mauler",
        "{1}{R}",
        &["Elemental", "Warrior"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{R}")],
            vec![],
            Effect::seq(vec![
                Effect::pump_self(1, 0),
                Effect::gain_keyword(Objects::This, Menace),
            ]),
        )
        .with_text("{1}{R}: This creature gets +1/+0 and gains menace until end of turn."),
    )
}
