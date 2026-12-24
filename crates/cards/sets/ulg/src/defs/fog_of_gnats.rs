use crate::helpers::*;
use crate::ids::FOG_OF_GNATS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Fog of Gnats: Flying
// {B}: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FOG_OF_GNATS, "Fog of Gnats", "{B}{B}", &["Insect"], 1, 1)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::activated(vec![mana("{B}")], vec![], Effect::regenerate(Objects::This))
                .with_text("{B}: Regenerate this creature."),
        )
}
