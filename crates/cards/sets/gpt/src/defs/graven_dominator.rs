use crate::ids::GRAVEN_DOMINATOR;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Graven Dominator: Flying
// Haunt (When this creature dies, exile it haunting target creature.)
// When this creature enters or the creature it haunts dies, each other creature has base power and toughness 1/1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRAVEN_DOMINATOR,
        "Graven Dominator",
        "{4}{W}{W}",
        &["Gargoyle"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::haunt())
    .when_enters_or_haunted_dies(
        vec![],
        // Rule 611.2c: the creatures at resolution.
        Effect::set_base_power_toughness(
            Objects::Matching(ObjectFilter::creature().other()),
            Amount::Fixed(1),
            Amount::Fixed(1),
            true,
        ),
        "When this creature enters or the creature it haunts dies, each other creature has base power and toughness 1/1 until end of turn.",
    )
}
