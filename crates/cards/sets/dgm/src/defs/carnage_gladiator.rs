use crate::helpers::*;
use crate::ids::CARNAGE_GLADIATOR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, That};
use mtg_engine_core::target::ObjectFilter;

// Carnage Gladiator: Whenever a creature blocks, that creature's controller loses 1 life.
// {1}{B}{R}: Regenerate this creature.
pub fn card() -> CardDefinition {
    // Rule 509.3a: once for each creature that blocks.
    CardDefinition::creature(
        CARNAGE_GLADIATOR,
        "Carnage Gladiator",
        "{2}{B}{R}",
        &["Skeleton", "Warrior"],
        4,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::Blocks {
                what: ObjectFilter::creature(),
                each_creature: false,
                blocked: None,
            },
            vec![],
            lose(1, PlayerRef::ControllerOf(That::Triggering)),
        )
        .with_text("Whenever a creature blocks, that creature's controller loses 1 life."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{B}{R}")],
            vec![],
            Effect::regenerate(Objects::This),
        )
        .with_text("{1}{B}{R}: Regenerate this creature."),
    )
}
