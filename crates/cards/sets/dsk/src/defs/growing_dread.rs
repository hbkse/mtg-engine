use crate::helpers::*;
use crate::ids::GROWING_DREAD;
use mtg_engine_core::ability::{Ability, Keyword::Flash, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};

// Growing Dread: Flash
// When this enchantment enters, manifest dread. (Look at the top two cards of your library. Put one onto the battlefield face down as a 2/2 creature and the other into your graveyard. Turn it face up any time for its mana cost if it's a creature card.)
// Whenever you turn a permanent face up, put a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(GROWING_DREAD, "Growing Dread", "{G}{U}")
        .with_keywords(&[Flash])
        .with_ability(
            Ability::when_enters(Effect::manifest_dread())
                .with_text("When this enchantment enters, manifest dread."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::On(EventFilter::new(EventKind::TurnedFaceUp).by(Who::You)),
                vec![],
                plus_one(Objects::Triggering, 1),
            )
            .with_text("Whenever you turn a permanent face up, put a +1/+1 counter on it."),
        )
}
