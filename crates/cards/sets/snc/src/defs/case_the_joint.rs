use crate::ids::CASE_THE_JOINT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};

// Case the Joint: Draw two cards, then look at the top card of each player's library.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CASE_THE_JOINT, "Case the Joint", "{3}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::draw(2),
            Effect::LookAt {
                what: Objects::TopOfLibrary {
                    of: PlayerRef::EachPlayer,
                    count: Box::new(Amount::Fixed(1)),
                },
                player: PlayerRef::Controller,
            },
        ]),
    )
}
