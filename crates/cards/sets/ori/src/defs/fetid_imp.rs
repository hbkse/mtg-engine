use crate::helpers::*;
use crate::ids::FETID_IMP;
use mtg_engine_core::ability::{
    Ability,
    Keyword::{Deathtouch, Flying},
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Fetid Imp: Flying
// {B}: This creature gains deathtouch until end of turn. (Any amount of damage it deals to a creature is enough to destroy it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(FETID_IMP, "Fetid Imp", "{1}{B}", &["Imp"], 1, 2)
        .with_keywords(&[Flying])
        .with_ability(
            Ability::activated(
                vec![mana("{B}")],
                vec![],
                Effect::gain_keyword(Objects::This, Deathtouch),
            )
            .with_text("{B}: This creature gains deathtouch until end of turn."),
        )
}
