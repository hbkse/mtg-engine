use crate::ids::BURGEONING;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::ObjectFilter;

// Burgeoning: Whenever an opponent plays a land, you may put a land card from your hand onto the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(BURGEONING, "Burgeoning", "{G}").with_ability(
        Ability::triggered(
            Trigger::On(EventFilter::new(EventKind::LandPlayed).by(Who::Opponent)),
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Controller),
                filter: ObjectFilter::card_in_hand().with_type(CardType::Land),
                min: 0,
                max: 1,
                destination: CardDestination::Battlefield,
                rest: RestDestination::Stay,
                together: vec![],
            },
        )
        .with_text("Whenever an opponent plays a land, you may put a land card from your hand onto the battlefield."),
    )
}
