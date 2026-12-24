use crate::helpers::*;
use crate::ids::KATHARI_REMNANT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Kathari Remnant: Flying
// {B}: Regenerate this creature.
// Cascade (When you cast this spell, exile cards from the top of your library until you exile a nonland card that costs less. You may cast it without paying its mana cost. Put the exiled cards on the bottom in a random order.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KATHARI_REMNANT,
        "Kathari Remnant",
        "{2}{U}{B}",
        &["Bird", "Skeleton"],
        0,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(vec![mana("{B}")], vec![], Effect::regenerate(Objects::This))
            .with_text("{B}: Regenerate this creature."),
    )
    .with_ability(Ability::cascade())
}
