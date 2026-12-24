use crate::helpers::*;
use crate::ids::VOLRATH_THE_FALLEN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Volrath the Fallen: {1}{B}, Discard a creature card: Volrath gets +X/+X until end of turn, where X is the discarded card's mana value.
pub fn card() -> CardDefinition {
    let x = || Amount::Quantity {
        of: Objects::PaidForCost,
        what: Quantity::ManaValue,
    };
    CardDefinition::creature(VOLRATH_THE_FALLEN, "Volrath the Fallen", "{3}{B}{B}{B}", &["Phyrexian", "Shapeshifter"], 6, 4)
    .legendary()
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}{B}"),
                Cost::DiscardMatching(ObjectFilter::card_in_hand().with_type(CardType::Creature)),
            ],
            vec![],
            Effect::Pump {
                what: Objects::This,
                power: x(),
                toughness: x(),
            },
        )
        .with_text("{1}{B}, Discard a creature card: Volrath gets +X/+X until end of turn, where X is the discarded card's mana value."),
    )
}
