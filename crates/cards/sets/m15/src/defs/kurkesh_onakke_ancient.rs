use crate::helpers::*;
use crate::ids::KURKESH_ONAKKE_ANCIENT;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Kurkesh, Onakke Ancient: Whenever you activate an ability of an artifact, if it isn't a mana ability, you may pay {R}. If you do, copy that ability. You may choose new targets for the copy.
pub fn card() -> CardDefinition {
    // Rule 605.1a: mana abilities don't trigger it (no activation event).
    CardDefinition::creature(
        KURKESH_ONAKKE_ANCIENT,
        "Kurkesh, Onakke Ancient",
        "{2}{R}{R}",
        &["Ogre", "Spirit"],
        4,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::AbilityActivated)
                    .by(Who::You)
                    .with(EventPredicate::Source(
                        ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Artifact),
                    )),
            ),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{R}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::CopyAbility { target: Objects::TriggeringOther })),
                otherwise: None,
            },
        )
        .with_text("Whenever you activate an ability of an artifact, if it isn't a mana ability, you may pay {R}. If you do, copy that ability. You may choose new targets for the copy."),
    )
}
