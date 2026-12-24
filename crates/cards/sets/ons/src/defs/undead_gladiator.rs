use crate::helpers::*;
use crate::ids::UNDEAD_GLADIATOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::*;

// Undead Gladiator: {1}{B}, Discard a card: Return this card from your graveyard to your hand. Activate only during your upkeep.
// Cycling {1}{B} ({1}{B}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UNDEAD_GLADIATOR,
        "Undead Gladiator",
        "{1}{B}{B}",
        &["Zombie", "Barbarian"],
        3,
        1,
    )
    .with_ability(graveyard_ability(
        vec![
            mana("{1}{B}"),
            Cost::DiscardMatching(ObjectFilter::card_in_hand()),
        ],
        Effect::ReturnToHand(Objects::This),
        Some(Condition::All(vec![
            Condition::YourTurn,
            Condition::DuringStep(Step::Upkeep),
        ])),
        "{1}{B}, Discard a card: Return this card from your graveyard to your hand. Activate only during your upkeep.",
    ))
    .with_ability(Ability::cycling("{1}{B}"))
}
