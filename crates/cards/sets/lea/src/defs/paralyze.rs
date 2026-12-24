use crate::helpers::*;
use crate::ids::PARALYZE;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Paralyze: Enchant creature
// When this Aura enters, tap enchanted creature.
// Enchanted creature doesn't untap during its controller's untap step.
// At the beginning of the upkeep of enchanted creature's controller, that player may pay {4}. If the player does, untap the creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(PARALYZE, "Paralyze", "{B}", ObjectFilter::creature())
        .with_ability(
            Ability::when_enters(Effect::Tap(Objects::Attached))
                .with_text("When this Aura enters, tap enchanted creature."),
        )
        // Rule 502.3: it doesn't untap.
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached(),
            restriction: Restriction::DoesntUntap,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::On(
                    EventFilter::new(EventKind::StepBegan)
                        .with(EventPredicate::Step(Step::Upkeep))
                        .with(EventPredicate::PlayerIs(PlayerRef::ControllerOfAttached)),
                ),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Triggering,
                    cost: ResolutionCost::Mana {
                        mana: cost("{4}"),
                        life: 0,
                    },
                    then: Some(Box::new(Effect::Untap(Objects::Triggering))),
                    otherwise: None,
                },
            )
            .with_text("At the beginning of the upkeep of enchanted creature's controller, that player may pay {4}. If the player does, untap the creature."),
        )
}
