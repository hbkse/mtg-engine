use crate::helpers::*;
use crate::ids::LIVING_AIRSHIP;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Living Airship: Flying
// {2}{G}: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LIVING_AIRSHIP,
        "Living Airship",
        "{3}{U}",
        &["Metathran"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{2}{G}")],
            vec![],
            Effect::regenerate(Objects::This),
        )
        .with_text("{2}{G}: Regenerate this creature."),
    )
}
