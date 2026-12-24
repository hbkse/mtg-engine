use crate::helpers::*;
use crate::ids::TINYBONES_POCKET_NUISANCE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Tinybones, Pocket Nuisance: When Tinybones enters, each opponent discards a card. Whenever a player discards one or more cards, Tinybones deals 1 damage to each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TINYBONES_POCKET_NUISANCE,
        "Tinybones, Pocket Nuisance",
        "{2}{B}",
        &["Skeleton", "Rogue"],
        2,
        1,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::Discard {
            player: PlayerRef::EachOpponent,
            count: Some(mtg_engine_core::effect::Amount::Fixed(1)),
        })
        .with_text("When Tinybones enters, each opponent discards a card."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::DiscardsOneOrMore { who: Who::Any },
            vec![],
            damage_each_opponent(1),
        )
        .with_text("Whenever a player discards one or more cards, Tinybones deals 1 damage to each opponent."),
    )
}
