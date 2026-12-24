use crate::helpers::*;
use crate::ids::ONE_THOUSAND_LASHES;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// One Thousand Lashes: Enchant creature
// Enchanted creature can't attack or block, and its activated abilities can't be activated.
// At the beginning of the upkeep of enchanted creature's controller, that player loses 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        ONE_THOUSAND_LASHES,
        "One Thousand Lashes",
        "{2}{W}{B}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::CantAttackOrBlock,
    }))
    .with_ability(Ability::Static(StaticAbility::cant_be_activated(
        ObjectFilter::attached(),
    )))
    .with_ability(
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
