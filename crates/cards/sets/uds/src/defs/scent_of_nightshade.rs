use crate::helpers::*;
use crate::ids::SCENT_OF_NIGHTSHADE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::TargetSpec;

// Scent of Nightshade: Reveal any number of black cards in your hand. Target creature gets -X/-X until end of turn, where X is the number of cards revealed this way.
pub fn card() -> CardDefinition {
    let x = || Amount::Scaled(Box::new(cards_revealed()), -1);
    CardDefinition::instant(SCENT_OF_NIGHTSHADE, "Scent of Nightshade", "{1}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            reveal_any_number(cards_of(Color::Black)),
            Effect::Pump {
                what: Objects::Target(0),
                power: x(),
                toughness: x(),
            },
        ]),
    )
}
