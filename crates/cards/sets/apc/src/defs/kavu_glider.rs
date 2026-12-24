use crate::helpers::*;
use crate::ids::KAVU_GLIDER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Kavu Glider: {W}: This creature gets +0/+1 until end of turn.
// {U}: This creature gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KAVU_GLIDER, "Kavu Glider", "{2}{R}", &["Kavu"], 2, 1)
        .with_ability(
            Ability::activated(vec![mana("{W}")], vec![], Effect::pump_self(0, 1))
                .with_text("{W}: This creature gets +0/+1 until end of turn."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{U}")],
                vec![],
                Effect::gain_keyword(Objects::This, Keyword::Flying),
            )
            .with_text("{U}: This creature gains flying until end of turn."),
        )
}
