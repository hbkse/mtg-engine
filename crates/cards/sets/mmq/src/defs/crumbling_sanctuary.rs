use crate::ids::CRUMBLING_SANCTUARY;
use mtg_engine_core::ability::*;
use mtg_engine_core::ability::{ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;

// Crumbling Sanctuary: If damage would be dealt to a player, that player exiles that many cards from the top of their library instead.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CRUMBLING_SANCTUARY, "Crumbling Sanctuary", "{5}")
        // Rule 614.1a. Cards that aren't
        // there aren't exiled (ruling).
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::DamageDealt {
                source: ObjectFilter::in_zone(FilterZone::Any),
                opponents_only: false,
                combat: None,
                to: None,
                to_player: Some(Who::Any),
            },
            instead: Instead::Effect(Box::new(Effect::exile(Objects::TopOfLibrary {
                of: PlayerRef::Triggering,
                count: Box::new(Amount::EventAmount),
            }))),
        }))
}
