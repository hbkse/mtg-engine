use crate::helpers::*;
use crate::ids::SOUL_BLEED;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Soul Bleed: Enchant creature
// At the beginning of the upkeep of enchanted creature's controller, that player loses 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::aura(SOUL_BLEED, "Soul Bleed", "{2}{B}", ObjectFilter::creature()).with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::StepBegan)
                    .with(EventPredicate::Step(Step::Upkeep))
                    .with(EventPredicate::PlayerIs(PlayerRef::ControllerOfAttached)),
            ),
            vec![],
            lose(1, PlayerRef::Triggering),
        )
        .with_text("At the beginning of the upkeep of enchanted creature's controller, that player loses 1 life."),
    )
}
