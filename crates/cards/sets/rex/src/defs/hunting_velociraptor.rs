use crate::helpers::*;
use crate::ids::HUNTING_VELOCIRAPTOR;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Hunting Velociraptor: First strike
// Dinosaur spells you cast have prowl {2}{R}. (You may cast a spell for its prowl cost if you dealt combat damage to a player this turn with a creature with any of its creature types.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HUNTING_VELOCIRAPTOR,
        "Hunting Velociraptor",
        "{2}{R}",
        &["Dinosaur"],
        3,
        2,
    )
    .with_keywords(&[Keyword::FirstStrike])
    // Rule 610.5.
    .with_ability(Ability::Static(StaticAbility::SpellsYouCastHave {
        spells: ObjectFilter::spell().subtype("Dinosaur"),
        ability: Box::new(Ability::prowl("{2}{R}")),
    }))
}
