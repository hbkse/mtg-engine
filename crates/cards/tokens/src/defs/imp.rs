use crate::tokens::creature;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;

/// A 2/2 red Imp creature token with "When this creature dies, it deals 2
/// damage to each opponent."
pub fn token() -> CardDefinition {
    creature("Imp", &[Color::Red], &["Imp"], 2, 2).with_ability(
        Ability::when_dies(Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Players(PlayerRef::EachOpponent),
            amount: Amount::Fixed(2),
        })
        .with_text("When this creature dies, it deals 2 damage to each opponent."),
    )
}
