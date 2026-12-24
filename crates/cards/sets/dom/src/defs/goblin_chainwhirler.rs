use crate::helpers::*;
use crate::ids::GOBLIN_CHAINWHIRLER;
use mtg_engine_core::ability::{Ability, Keyword::FirstStrike};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};

// Goblin Chainwhirler: First strike
// When this creature enters, it deals 1 damage to each opponent and each creature and planeswalker they control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_CHAINWHIRLER,
        "Goblin Chainwhirler",
        "{R}{R}{R}",
        &["Goblin", "Warrior"],
        3,
        3,
    )
    .with_keywords(&[FirstStrike])
    .with_ability(
        Ability::when_enters(Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Several(vec![
                DamageTo::Players(PlayerRef::EachOpponent),
                DamageTo::Each(creature_or_planeswalker().opponent_controls()),
            ]),
            amount: Amount::Fixed(1),
        })
        .with_text("When this creature enters, it deals 1 damage to each opponent and each creature and planeswalker they control."),
    )
}
