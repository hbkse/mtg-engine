use crate::helpers::*;
use crate::ids::HORN_OF_GREED;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind};

// Horn of Greed: Whenever a player plays a land, that player draws a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(HORN_OF_GREED, "Horn of Greed", "{3}").with_ability(
        Ability::triggered(
            Trigger::On(EventFilter::new(EventKind::LandPlayed).by(Who::Any)),
            vec![],
            Effect::DrawCards {
                player: PlayerRef::Triggering,
                count: Amount::Fixed(1),
            },
        )
        .with_text("Whenever a player plays a land, that player draws a card."),
    )
}
