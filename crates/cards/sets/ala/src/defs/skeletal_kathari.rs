use crate::helpers::*;
use crate::ids::SKELETAL_KATHARI;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Skeletal Kathari: Flying
// {B}, Sacrifice a creature: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKELETAL_KATHARI,
        "Skeletal Kathari",
        "{4}{B}",
        &["Bird", "Skeleton"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![
                mana("{B}"),
                Cost::SacrificeMatching(ObjectFilter::creature().you_control()),
            ],
            vec![],
            Effect::regenerate(Objects::This),
        )
        .with_text("{B}, Sacrifice a creature: Regenerate this creature."),
    )
}
