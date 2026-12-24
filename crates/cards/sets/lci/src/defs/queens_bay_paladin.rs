use crate::ids::QUEENS_BAY_PALADIN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Queen's Bay Paladin: Whenever this creature enters or attacks, return up to one target Vampire card from your graveyard to the battlefield with a finality counter on it. You lose life equal to its mana value. (If a creature with a finality counter on it would die, exile it instead.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        QUEENS_BAY_PALADIN,
        "Queen's Bay Paladin",
        "{3}{B}{B}",
        &["Vampire", "Knight"],
        5,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_control()
                    .subtype("Vampire"),
            )
            .optional()],
            Effect::seq(vec![
                Effect::PutOntoBattlefield {
                    what: Objects::Target(0),
                    owner_controls: false,
                    tapped: false,
                    counters: vec![(CounterKind::finality(), Amount::Fixed(1))],
                    under: None,
                    attached_to: None,
                },
                Effect::LoseLife {
                    player: PlayerRef::Controller,
                    // The card's, not the permanent's.
                    amount: Amount::Quantity {
                        of: Objects::Target(0),
                        what: Quantity::CardManaValue,
                    },
                },
            ]),
        )
        .with_text("Whenever this creature enters or attacks, return up to one target Vampire card from your graveyard to the battlefield with a finality counter on it. You lose life equal to its mana value."),
    )
}
