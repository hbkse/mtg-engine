use crate::helpers::*;
use crate::ids::GLIMMERING_ANGEL;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Glimmering Angel: Flying
// {U}: This creature gains shroud until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GLIMMERING_ANGEL,
        "Glimmering Angel",
        "{3}{W}",
        &["Angel"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{U}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Shroud),
        )
        .with_text("{U}: This creature gains shroud until end of turn."),
    )
}
