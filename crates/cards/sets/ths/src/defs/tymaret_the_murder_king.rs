use crate::helpers::*;
use crate::ids::TYMARET_THE_MURDER_KING;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Tymaret, the Murder King: {1}{R}, Sacrifice another creature: Tymaret deals 2 damage to target player or planeswalker.
// {1}{B}, Sacrifice a creature: Return this card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TYMARET_THE_MURDER_KING,
        "Tymaret, the Murder King",
        "{B}{R}",
        &["Zombie", "Warrior"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}{R}"),
                Cost::SacrificeMatching(ObjectFilter::creature().other()),
            ],
            vec![TargetSpec::player_or_planeswalker()],
            Effect::damage(2, 0),
        )
        .with_text("{1}{R}, Sacrifice another creature: Tymaret deals 2 damage to target player or planeswalker."),
    )
    .with_ability(graveyard_ability(
        vec![
            mana("{1}{B}"),
            Cost::SacrificeMatching(ObjectFilter::creature()),
        ],
        Effect::ReturnToHand(Objects::This),
        None,
        "{1}{B}, Sacrifice a creature: Return this card from your graveyard to your hand.",
    ))
}
