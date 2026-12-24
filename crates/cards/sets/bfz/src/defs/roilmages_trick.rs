use crate::helpers::*;
use crate::ids::ROILMAGES_TRICK;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Roilmage's Trick: Converge — Creatures your opponents control get -X/-0 until end of turn, where X is the number of colors of mana spent to cast this spell.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ROILMAGES_TRICK, "Roilmage's Trick", "{3}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Pump {
                what: Objects::Matching(opponents_creatures()),
                power: Amount::Scaled(Box::new(colors_spent()), -1),
                toughness: Amount::Fixed(0),
            },
            Effect::draw(1),
        ]),
    )
}
