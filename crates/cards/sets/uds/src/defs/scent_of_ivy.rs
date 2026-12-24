use crate::helpers::*;
use crate::ids::SCENT_OF_IVY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::TargetSpec;

// Scent of Ivy: Reveal any number of green cards in your hand. Target creature gets +X/+X until end of turn, where X is the number of cards revealed this way.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SCENT_OF_IVY, "Scent of Ivy", "{G}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            reveal_any_number(cards_of(Color::Green)),
            Effect::Pump {
                what: Objects::Target(0),
                power: cards_revealed(),
                toughness: cards_revealed(),
            },
        ]),
    )
}
