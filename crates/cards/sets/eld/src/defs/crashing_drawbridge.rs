use crate::helpers::*;
use crate::ids::CRASHING_DRAWBRIDGE;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};

// Crashing Drawbridge: Defender
// {T}: Creatures you control gain haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CRASHING_DRAWBRIDGE,
        "Crashing Drawbridge",
        "{2}",
        &["Wall"],
        0,
        4,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Defender])
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            // Rule 611.2c: the creatures on the battlefield as it resolves.
            Effect::gain_keyword(Objects::Matching(creatures_you_control()), Keyword::Haste),
        )
        .with_text("{T}: Creatures you control gain haste until end of turn."),
    )
}
