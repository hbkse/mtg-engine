use crate::helpers::*;
use crate::ids::EXTRACT_FROM_DARKNESS;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Extract from Darkness: Each player mills two cards. Then you put a creature card from a graveyard onto the battlefield under your control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(EXTRACT_FROM_DARKNESS, "Extract from Darkness", "{3}{U}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Mill {
                player: PlayerRef::EachPlayer,
                count: Amount::Fixed(2),
            },
            Effect::choose_objects(
                PlayerRef::Controller,
                ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
                1,
            )
            .named("chosen"),
            Effect::PutOntoBattlefield {
                what: Objects::named("chosen"),
                owner_controls: false,
                under: Some(PlayerRef::Controller),
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
        ]),
    )
}
