use crate::ids::SACRED_GROUND;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter};

// Sacred Ground: Whenever a spell or ability an opponent controls causes a land to be put into your graveyard from the battlefield, return that card to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SACRED_GROUND, "Sacred Ground", "{1}{W}").with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::ZoneChange)
                    .object(
                        ObjectFilter::in_zone(FilterZone::Any)
                            .with_type(CardType::Land)
                            .owned_by(ControllerFilter::You),
                    )
                    .with(EventPredicate::From(FilterZone::Battlefield))
                    .with(EventPredicate::To(FilterZone::Graveyard))
                    .with(EventPredicate::CauseControlledBy(Who::Opponent)),
            ),
            vec![],
            Effect::PutOntoBattlefield {
                what: Objects::Triggering,
                owner_controls: true,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
        )
        .with_text("Whenever a spell or ability an opponent controls causes a land to be put into your graveyard from the battlefield, return that card to the battlefield."),
    )
}
