use crate::helpers::*;
use crate::ids::STAB_WOUND;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Stab Wound: Enchant creature
// Enchanted creature gets -2/-2.
// At the beginning of the upkeep of enchanted creature's controller, that player loses 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::aura(STAB_WOUND, "Stab Wound", "{2}{B}", ObjectFilter::creature())
        .with_ability(Ability::anthem(ObjectFilter::attached(), -2, -2))
        .with_ability(
            Ability::triggered(
                Trigger::On(
                    EventFilter::new(EventKind::StepBegan)
                        .with(EventPredicate::Step(Step::Upkeep))
                        .with(EventPredicate::PlayerIs(PlayerRef::ControllerOfAttached)),
                ),
                vec![],
                lose(2, PlayerRef::Triggering),
            )
            .with_text("At the beginning of the upkeep of enchanted creature's controller, that player loses 2 life."),
        )
}
