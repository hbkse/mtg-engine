use crate::helpers::*;
use crate::ids::AZORIUS_AETHERMAGE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Azorius Aethermage: Whenever a permanent is returned to your hand, you may pay {1}. If you do, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AZORIUS_AETHERMAGE,
        "Azorius Aethermage",
        "{1}{W}{U}",
        &["Human", "Wizard"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::ZoneChange)
                    .from(FilterZone::Battlefield)
                    .to(FilterZone::Hand)
                    .object(ObjectFilter::permanent().you_own()),
            ),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{1}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::draw(1))),
                otherwise: None,
            },
        )
        .with_text("Whenever a permanent is returned to your hand, you may pay {1}. If you do, draw a card."),
    )
}
