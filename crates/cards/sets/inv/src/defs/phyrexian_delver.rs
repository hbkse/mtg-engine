use crate::helpers::*;
use crate::ids::PHYREXIAN_DELVER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::TargetSpec;

// Phyrexian Delver: When this creature enters, return target creature card from your graveyard to the battlefield. You lose life equal to that card's mana value.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PHYREXIAN_DELVER, "Phyrexian Delver", "{3}{B}{B}", &["Phyrexian", "Zombie"], 3, 2)
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(creature_card_in_your_graveyard())],
            Effect::seq(vec![
                Effect::put_onto_battlefield(Objects::Target(0)),
                Effect::LoseLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Quantity {
                        of: Objects::Target(0),
                        what: Quantity::CardManaValue,
                    },
                },
            ]),
        )
        .with_text("When this creature enters, return target creature card from your graveyard to the battlefield. You lose life equal to that card's mana value."),
    )
}
