use crate::helpers::*;
use crate::ids::SEARCHLIGHT_GEIST;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Searchlight Geist: Flying
// {3}{B}: This creature gains deathtouch until end of turn. (Any amount of damage it deals to a creature is enough to destroy it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SEARCHLIGHT_GEIST,
        "Searchlight Geist",
        "{2}{B}",
        &["Spirit"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{3}{B}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Deathtouch),
        )
        .with_text("{3}{B}: This creature gains deathtouch until end of turn."),
    )
}
