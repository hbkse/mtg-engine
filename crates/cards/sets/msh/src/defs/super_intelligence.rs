use crate::ids::SUPER_INTELLIGENCE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Super Intelligence: Enchant creature
// At the beginning of the upkeep of enchanted creature's controller, that player draws a card.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SUPER_INTELLIGENCE,
        "Super Intelligence",
        "{U}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::StepBegan)
                    .with(EventPredicate::Step(Step::Upkeep))
                    .with(EventPredicate::PlayerIs(PlayerRef::ControllerOfAttached)),
            ),
            vec![],
            Effect::DrawCards {
                player: PlayerRef::Triggering,
                count: Amount::Fixed(1),
            },
        )
        .with_text("At the beginning of the upkeep of enchanted creature's controller, that player draws a card."),
    )
}
