use crate::helpers::*;
use crate::ids::SPROUTING_PHYTOHYDRA;
use mtg_engine_core::ability::{Ability, CopyExceptions, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Sprouting Phytohydra: Defender (This creature can't attack.)
// Whenever this creature is dealt damage, you may create a token that's a copy of this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPROUTING_PHYTOHYDRA,
        "Sprouting Phytohydra",
        "{4}{G}",
        &["Plant", "Hydra"],
        0,
        2,
    )
    .with_keywords(&[Keyword::Defender])
    .with_ability(
        Ability::triggered(
            // Once for all the damage dealt at the same time (603.2c).
            Trigger::dealt_damage(ObjectFilter::attached_self()),
            vec![],
            Effect::Optional {
                effect: Box::new(token_copy(Objects::This, CopyExceptions::default())),
            },
        )
        .with_text("Whenever this creature is dealt damage, you may create a token that's a copy of this creature."),
    )
}
