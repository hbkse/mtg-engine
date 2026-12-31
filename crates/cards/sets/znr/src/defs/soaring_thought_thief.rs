use crate::helpers::*;
use crate::ids::SOARING_THOUGHT_THIEF;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Soaring Thought-Thief: Flash
// Flying
// As long as an opponent has eight or more cards in their graveyard, Rogues you control get +1/+0.
// Whenever one or more Rogues you control attack, each opponent mills two cards.
pub fn card() -> CardDefinition {
    let rogues = || ObjectFilter::permanent().you_control().subtype("Rogue");
    CardDefinition::creature(
        SOARING_THOUGHT_THIEF,
        "Soaring Thought-Thief",
        "{U}{B}",
        &["Human", "Rogue"],
        1,
        3,
    )
    .with_keywords(&[Flash, Flying])
    .with_ability(self_static(
        opponent_has_eight_in_graveyard(),
        StaticAbility::ModifyPowerToughness {
            filter: rogues(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(0),
        },
    ))
    .with_ability(
        Ability::triggered(
            Trigger::attack_with(Who::You, rogues(), 1),
            vec![],
            Effect::Mill {
                player: PlayerRef::EachOpponent,
                count: Amount::Fixed(2),
            },
        )
        .with_text(
            "Whenever one or more Rogues you control attack, each opponent mills two cards.",
        ),
    )
}
