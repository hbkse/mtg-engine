use crate::helpers::*;
use crate::ids::GLINT_HORN_BUCCANEER;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Glint-Horn Buccaneer: Haste
// Whenever you discard a card, this creature deals 1 damage to each opponent.
// {1}{R}, Discard a card: Draw a card. Activate only if this creature is attacking.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GLINT_HORN_BUCCANEER,
        "Glint-Horn Buccaneer",
        "{1}{R}{R}",
        &["Minotaur", "Pirate"],
        2,
        4,
    )
    .with_keywords(&[Haste])
    .with_ability(
        Ability::triggered(
            Trigger::discards(Who::You),
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::EachOpponent),
                amount: Amount::Fixed(1),
            },
        )
        .with_text("Whenever you discard a card, this creature deals 1 damage to each opponent."),
    )
    .with_ability(
        activated(
            vec![mana("{1}{R}"), Cost::DiscardCard],
            vec![],
            Effect::draw(1),
            false,
            false,
            Some(Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::creature().attacking(),
            }),
        )
        .with_text(
            "{1}{R}, Discard a card: Draw a card. Activate only if this creature is attacking.",
        ),
    )
}
