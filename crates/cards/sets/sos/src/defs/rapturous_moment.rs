use crate::ids::RAPTUROUS_MOMENT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, PlayerRef};
use mtg_engine_core::mana::ManaType::*;

// Rapturous Moment: Draw three cards, then discard two cards. Add {U}{U}{R}{R}{R}.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RAPTUROUS_MOMENT, "Rapturous Moment", "{4}{U}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::draw(3),
            Effect::Discard {
                player: PlayerRef::Controller,
                count: Some(Amount::Fixed(2)),
            },
            Effect::produce(ManaProduce::Fixed(vec![Blue, Blue, Red, Red, Red])),
        ]),
    )
}
