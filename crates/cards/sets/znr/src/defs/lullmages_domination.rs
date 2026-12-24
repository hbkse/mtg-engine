use crate::helpers::*;
use crate::ids::LULLMAGES_DOMINATION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Lullmage's Domination: This spell costs {3} less to cast if it targets a creature whose controller has eight or more cards in their graveyard.
// Gain control of target creature with mana value X.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        LULLMAGES_DOMINATION,
        "Lullmage's Domination",
        "{X}{U}{U}{U}",
    )
    .with_ability(Ability::CostsLess {
        amount: 3,
        per: None,
        condition: Some(Condition::ForAnyPlayer {
            players: PlayerRef::ControllerOfTarget(0),
            condition: Box::new(Condition::AmountAtLeast {
                amount: count(ObjectFilter::card_in_graveyard().controlled_by_that_player()),
                n: 8,
            }),
        }),
    })
    .spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().mana_value_amount(Amount::X),
        )],
        Effect::GainControl {
            what: Objects::Target(0),
            player: PlayerRef::Controller,
            until_end_of_turn: false,
        },
    )
}
