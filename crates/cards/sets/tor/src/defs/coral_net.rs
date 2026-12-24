use crate::helpers::*;
use crate::ids::CORAL_NET;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Coral Net: Enchant green or white creature
// Enchanted creature has "At the beginning of your upkeep, sacrifice this creature unless you discard a card."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        CORAL_NET,
        "Coral Net",
        "{U}",
        ObjectFilter::creature().with(Predicate::Color(vec![Color::Green, Color::White])),
    )
    .with_ability(attached_has(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            unless_paid(
                PlayerRef::Controller,
                ResolutionCost::Discard { count: 1 },
                Effect::sacrifice(Objects::This),
            ),
        )
        .with_text(
            "At the beginning of your upkeep, sacrifice this creature unless you discard a card.",
        ),
    ))
}
