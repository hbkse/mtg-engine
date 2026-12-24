use crate::helpers::*;
use crate::ids::MALACH_OF_THE_DAWN;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Malach of the Dawn: Flying
// {W}{W}{W}: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MALACH_OF_THE_DAWN,
        "Malach of the Dawn",
        "{2}{W}{W}",
        &["Angel"],
        2,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{W}{W}{W}")],
            vec![],
            Effect::regenerate(Objects::This),
        )
        .with_text("{W}{W}{W}: Regenerate this creature."),
    )
}
