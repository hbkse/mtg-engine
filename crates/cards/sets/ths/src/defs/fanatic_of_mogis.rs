use crate::ids::FANATIC_OF_MOGIS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;

// Fanatic of Mogis: When this creature enters, it deals damage to each opponent equal to your devotion to red. (Each {R} in the mana costs of permanents you control counts toward your devotion to red.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FANATIC_OF_MOGIS,
        "Fanatic of Mogis",
        "{3}{R}",
        &["Minotaur", "Shaman"],
        4,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Players(PlayerRef::EachOpponent),
            amount: Amount::Devotion(vec![Color::Red]),
        })
        .with_text("When this creature enters, it deals damage to each opponent equal to your devotion to red."),
    )
}
