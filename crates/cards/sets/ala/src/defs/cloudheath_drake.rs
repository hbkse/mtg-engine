use crate::helpers::*;
use crate::ids::CLOUDHEATH_DRAKE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};

// Cloudheath Drake: Flying
// {1}{W}: This creature gains vigilance until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CLOUDHEATH_DRAKE,
        "Cloudheath Drake",
        "{4}{U}",
        &["Drake"],
        3,
        3,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{1}{W}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Vigilance),
        )
        .with_text("{1}{W}: This creature gains vigilance until end of turn."),
    )
}
