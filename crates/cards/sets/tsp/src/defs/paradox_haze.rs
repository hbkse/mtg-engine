use crate::ids::PARADOX_HAZE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::ControllerFilter;
use mtg_engine_core::turn::Step;

// Paradox Haze: Enchant player
// At the beginning of enchanted player's first upkeep each turn, that player gets an additional upkeep step after this step.
pub fn card() -> CardDefinition {
    CardDefinition::aura_enchanting_player(
        PARADOX_HAZE,
        "Paradox Haze",
        "{2}{U}",
        ControllerFilter::Any,
    )
    .with_ability(
        // Rule 500.10a: the step is theirs, on their turn.
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::StepBegan)
                    .with(EventPredicate::Step(Step::Upkeep))
                    .with(EventPredicate::PlayerIs(PlayerRef::EnchantedPlayer))
                    .nth(1),
            ),
            vec![],
            Effect::additional_step_for(PlayerRef::Triggering, Step::Upkeep),
        )
        .with_text("At the beginning of enchanted player's first upkeep each turn, that player gets an additional upkeep step after this step."),
    )
}
