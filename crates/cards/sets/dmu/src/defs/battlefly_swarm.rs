use crate::helpers::*;
use crate::ids::BATTLEFLY_SWARM;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Battlefly Swarm: Flying
// {B}: This creature gains deathtouch until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BATTLEFLY_SWARM,
        "Battlefly Swarm",
        "{B}",
        &["Phyrexian", "Insect"],
        1,
        1,
    )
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
