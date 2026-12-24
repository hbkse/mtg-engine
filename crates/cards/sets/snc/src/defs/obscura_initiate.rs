use crate::helpers::*;
use crate::ids::OBSCURA_INITIATE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Obscura Initiate: Flying
// {1}{W/B}: This creature gains lifelink until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OBSCURA_INITIATE,
        "Obscura Initiate",
        "{2}{U}",
        &["Bird", "Citizen"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{1}{W/B}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Lifelink),
        )
        .with_text("{1}{W/B}: This creature gains lifelink until end of turn."),
    )
}
