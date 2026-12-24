use crate::helpers::*;
use crate::ids::MINERS_BANE;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Miner's Bane: {2}{R}: This creature gets +1/+0 and gains trample until end of turn. (It can deal excess combat damage to the player or planeswalker it's attacking.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MINERS_BANE,
        "Miner's Bane",
        "{4}{R}{R}",
        &["Elemental"],
        6,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{R}")],
            vec![],
            Effect::seq(vec![
                Effect::pump_self(1, 0),
                Effect::gain_keyword(Objects::This, Trample),
            ]),
        )
        .with_text("{2}{R}: This creature gets +1/+0 and gains trample until end of turn."),
    )
}
