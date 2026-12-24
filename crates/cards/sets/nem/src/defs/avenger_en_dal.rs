use crate::helpers::*;
use crate::ids::AVENGER_EN_DAL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Avenger en-Dal: {2}{W}, {T}, Discard a card: Exile target attacking creature. Its controller gains life equal to its toughness.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AVENGER_EN_DAL,
        "Avenger en-Dal",
        "{1}{W}",
        &["Human", "Spellshaper"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{W}"), Cost::Tap, Cost::DiscardCard],
            vec![TargetSpec::object(ObjectFilter::creature().attacking())],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)),
                // Rule 608.2h: its last known toughness.
                Effect::GainLife {
                    player: PlayerRef::ControllerOfTarget(0),
                    amount: Amount::Quantity {
                        of: Objects::Target(0),
                        what: Quantity::Toughness,
                    },
                },
            ]),
        )
        .with_text("{2}{W}, {T}, Discard a card: Exile target attacking creature. Its controller gains life equal to its toughness."),
    )
}
