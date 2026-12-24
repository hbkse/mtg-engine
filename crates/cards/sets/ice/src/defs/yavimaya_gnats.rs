use crate::helpers::*;
use crate::ids::YAVIMAYA_GNATS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Yavimaya Gnats: Flying
// {G}: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        YAVIMAYA_GNATS,
        "Yavimaya Gnats",
        "{2}{G}",
        &["Insect"],
        0,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(vec![mana("{G}")], vec![], Effect::regenerate(Objects::This))
            .with_text("{G}: Regenerate this creature."),
    )
}
