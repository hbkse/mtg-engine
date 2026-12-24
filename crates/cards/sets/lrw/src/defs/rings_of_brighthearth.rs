use crate::helpers::*;
use crate::ids::RINGS_OF_BRIGHTHEARTH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::{EventFilter, EventKind};

// Rings of Brighthearth: Whenever you activate an ability, if it isn't a mana ability, you may pay {2}. If you do, copy that ability. You may choose new targets for the copy.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(RINGS_OF_BRIGHTHEARTH, "Rings of Brighthearth", "{3}").with_ability(
        Ability::triggered(
            // Rule 605.1a: mana abilities record no activation event.
            Trigger::On(EventFilter::new(EventKind::AbilityActivated).by(Who::You)),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{2}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::CopyAbility { target: Objects::TriggeringOther })),
                otherwise: None,
            },
        )
        .with_text("Whenever you activate an ability, if it isn't a mana ability, you may pay {2}. If you do, copy that ability. You may choose new targets for the copy."),
    )
}
