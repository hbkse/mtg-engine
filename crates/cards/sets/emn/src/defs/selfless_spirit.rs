use crate::helpers::*;
use crate::ids::SELFLESS_SPIRIT;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Selfless Spirit: Flying
// Sacrifice this creature: Creatures you control gain indestructible until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SELFLESS_SPIRIT,
        "Selfless Spirit",
        "{1}{W}",
        &["Spirit", "Cleric"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![],
            Effect::gain_keyword(
                Objects::Matching(creatures_you_control()),
                Keyword::Indestructible,
            ),
        )
        .with_text(
            "Sacrifice this creature: Creatures you control gain indestructible until end of turn.",
        ),
    )
}
