use crate::helpers::*;
use crate::ids::MISTWALKER;
use mtg_engine_core::ability::{
    Ability,
    Keyword::{Changeling, Flying},
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Mistwalker: Changeling (This card is every creature type.)
// Flying
// {1}{U}: This creature gets +1/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MISTWALKER, "Mistwalker", "{2}{U}", &["Shapeshifter"], 1, 4)
        .with_keywords(&[Changeling, Flying])
        .with_ability(
            Ability::activated(vec![mana("{1}{U}")], vec![], Effect::pump_self(1, -1))
                .with_text("{1}{U}: This creature gets +1/-1 until end of turn."),
        )
}
