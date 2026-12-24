use crate::helpers::*;
use crate::ids::MARTYR_OF_SPORES;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Martyr of Spores: {1}, Reveal X green cards from your hand, Sacrifice this creature: Target creature gets +X/+X until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MARTYR_OF_SPORES, "Martyr of Spores", "{G}", &["Human", "Shaman"], 1, 1)
        .with_ability(
            Ability::activated(
                vec![
                    mana("{1}"),
                    // Rule 107.3a: X is the number of cards revealed.
                    Cost::reveal_x_cards(ObjectFilter::card_in_hand().you_own().color(Color::Green)),
                    Cost::SacrificeThis,
                ],
                vec![TargetSpec::creature()],
                Effect::Pump {
                    what: Objects::Target(0),
                    power: Amount::X,
                    toughness: Amount::X,
                },
            )
            .with_text("{1}, Reveal X green cards from your hand, Sacrifice this creature: Target creature gets +X/+X until end of turn."),
        )
}
