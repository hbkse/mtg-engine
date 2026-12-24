use crate::ids::REANIMATE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Reanimate: Put target creature card from a graveyard onto the battlefield under your control. You lose life equal to that card's mana value.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(REANIMATE, "Reanimate", "{B}").spell(
        vec![TargetSpec::object(
            ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
        )],
        Effect::seq(vec![
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
            // Ruling: the card in the graveyard's, not the permanent's.
            Effect::LoseLife {
                player: PlayerRef::Controller,
                amount: Amount::Quantity {
                    of: Objects::Target(0),
                    what: Quantity::CardManaValue,
                },
            },
        ]),
    )
}
